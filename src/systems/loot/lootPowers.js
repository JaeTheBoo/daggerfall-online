// @ts-check
// ═══════════════════════════════════════════════════════════════════
// LOOT4 (2026-10-01) — THE KIT: WHAT A PIECE DOES.
//
// The Loot arc (bible/06-Systems/Loot-Arc.md section 6; Mac: "Do you
// wanna turn this into an arc and do all of the above?"). LR1's six
// affix kinds are numbers a wearer carries, folded onto the entity
// (systems/loot/lootRarity.js affixFold). Five more DO something, and they do
// it here, through the seams the Sigil Sets opened (SET2) - registered at
// import, each a no-op for anyone but MY entity, offline and online:
//
//   elemental   the BLOW modifier: that much of its element on every
//               blow of the weapon in hand at a foe - none on a foe
//               IMMUNE to it, half on one that RESISTS (the career's
//               own word, spellcast.js careerTolerance)
//   slayer      the BLOW modifier: its worth more (%, lineWorth.js) of the
//               weapon in hand's blow at its kind of foe (DFU's own four
//               groups: combat/formulas.js enemyEntityGroup)
//   leech       a STRIKE listener (the blow that LANDED, its final
//               damage): that share of it heals me, the fraction carried,
//               a weapon's lines and gems summed under LEECH_CAP (BAL7)
//   thorns      a LANDED-BLOW listener (sigilSetPowers.js - the one law
//               of a foe's blow that took my health): that share of the
//               hit before my armour back to the foe, all I wear under
//               THORNS_SHARE_MOST, never its last point (paidBack)
//   focus       a CAST COST modifier: that share off my spells'
//               magicka, all I wear summed under FOCUS_CAP
//   potency     BAL9c, a SPELL POWER modifier (systems/spell/spellPower.js):
//               that share more of my damage spell's landing at a foe,
//               all I wear summed under POTENCY_CAP
//   wellspring  BAL9c, a KILL listener: that share of my magicka back,
//               all I wear summed under WELLSPRING_MOST
//
// LOOT5 (section 7): EVERY LEGENDARY A POWER - the records' own (systems/
// lootRarity.js LEGENDARY_POWERS), done here through the same seams and a
// few more (my damage door's modifier, death save and hurt listener, my
// kills, the absorption roll, the magic round, the host door's finders).
// A power counts ONCE however many pieces carry it; a WEAPON's power rides
// that weapon's own blows (the rest of it while it is wielded); armour's
// and jewellery's ride every blow of mine. A power sleeps in a duel, as a
// set does (sigilSets.js setsDueling).
//
// NEVER ON A PLAYER (the arc's law 5): a blow at a player is a duel's,
// and the blow modifier refuses it; a duel's blow at me passes my damage
// door without asking the port (playerEntity.js hurtPlayer's `spare`),
// so no thorn answers it. The gate's Warden is out of every reach, as he
// is the sets' (his ward turns a blow whole; his strikes carry no mark).
// ═══════════════════════════════════════════════════════════════════

import {
  registerWeaponBlowMod,
  registerWholeBlowMod,
  registerEntityFold,
  entityMight,
  newMods,
  EMPTY_MODS,
} from '../entityMods.js';
import { ownPowers, servedRecord, memoryHeldFor } from '../ownPowers.js';
import { blowRoom, guardRoom } from '../powerCeiling.js'; // POWER-CEILING: the blow's one product, the guards' one share
import { effectSchool } from '../spellcost.js'; // LOOT15: Stendarr's Mercy reads a spell's school
import { hoodUp } from '../survival/temperature.js'; // LOOT15: Unseen reads the hood (HOOD-SAID's one law)
import {
  registerAttackResolutionListener,
  registerPlayerStrikeListener,
  enemyEntityGroup,
  ENEMY_GROUPS,
} from '../../combat/formulas.js';
import { registerSpellCostMod } from '../spellcost.js';
import { registerCastSpeedMod } from '../castSpeed.js'; // CAST-SPEED: the castSpeed lines' door onto a cast's rate
import { registerSpellPowerMod, registerSpellPierceMod, registerSpellSwing } from '../spell/spellPower.js'; // BAL9c: potency and the arcane three's doors onto a damage spell
import { hasSpecialAbility, SPECIAL_ABILITY, restIgnoresNoRegen } from '../rest/rest.js'; // BAL9c: a career that cannot regenerate magicka, rest's own gate
import {
  registerPlayerBlowLanded,
  pendingPlayerBlow,
  registerSpireRedoubt,
  spireRoomNow,
} from '../sigil/sigilSetPowers.js'; // EG-ZH: the Spire's recovery - the breach the player stands in, and the Redoubt's door
import { registerRollerLevel } from './lootLevelGate.js'; // LOOT-GATE
import { lootGateLevel } from '../mentorMode.js'; // LOOT-GATE, MENTOR2: the real level - a mentor is no young character
import { playerDoor, paidBack, oweFoe } from '../playerDoor.js'; // BAL5: a blow paid back never kills; OPEN-HAND: a follow-up owed to a relay's body
import { shortBladeFollowUps, shortBladeFollowUpWord } from '../../combat/shortBladeFollowUps.js';
import { showFollowUp } from '../../ui/hitNumbers.js'; // FIELD BUGS 2026-10-15e ROSE-SEEN: a follow-up's own number
import {
  lootRarityOn,
  validAffix,
  powerOf,
  powerIdsOf,
  registerLegendaryFind,
  readLines,
  countedPieces,
} from './lootRarity.js'; // GEM1: readLines, law 6's reading
import { equipTableOf } from '../equip.js';
import {
  registerPlayerDamageMod,
  registerPlayerDeathSave,
  registerPlayerHurtListener,
  registerPlayerDoorOpen,
  playerEntity,
} from '../../characters/playerEntity.js';
import { registerPlayerKillListener } from '../playerKills.js';
import { registerAbsorptionChance } from '../absorption.js';
import { registerMagicRoundHook, skyMinutes } from '../worldTick.js'; // TIME1: a moon power answers to the sky's night
import { setsDueling } from '../sigil/sigilSets.js';
import { addGoldPieces, addItem } from '../inventory.js';
import { packPayOf, sharedReward } from '../packGrowth.js';
import { tributeServed, tributeOfChange } from '../spoilHome.js'; // a home's Tribute, paid on the server's kill
import { createPellets } from '../thunderlock.js'; // GILDED1: the Hour Tolls gives a felling shot's pellet back
import { isGunTemplate } from '../../characters/thunderlockIds.js'; // GUNS-UNFOUND: a gun's shot is a pellet, a bow's an arrow
import { bowDamageArrow } from '../../combat/enemyEquipment.js'; // GUNS-UNFOUND: the Hourlock's bow gives its arrow back - the one arrow minter
import { isNight } from '../../world/worldClock.js';
import { skyClassicMinutes } from '../../net/skyLaw.js';
import { hudText } from '../notify.js';
import { doorRoll } from '../doorRoll.js'; // a game server's roll for a served blow
import { stealLife } from '../lifeSteal.js';
import { healMine, manaMine, _resetPlayerHealForTests } from '../playerHeal.js'; // SERPENT-SET: the one heal a power gives, below this file and the sets'
import { weaponSkillUsed } from '../../characters/weapons.js';
import { SKILLS } from '../skills.js';
import { armourSpellCost } from '../../combat/armourSpellCost.js';
import { playerInPvpFight } from '../../combat/pvpPotions.js';
import { armourCostOn } from '../../net/armourCostSwitch.js';
import { killNeverCounts } from '../killCounts.js';
import { healthShare } from '../../combat/healthShare.js'; // FIELD BUGS 2026-10-18f RELAY-SHARE: a body's share of its health, the one law
import { regenShare } from '../courtRules.js'; // AUDIT WORLD-EVENTS L1-3: Hist-Sap is a natural regeneration - a made level holds it
import { MENDING_KIND, mendingWakes, mendingRoundHeal } from './titansMending.js';
import { healthCountedByServer } from '../../net/gsHealthCounted.js';
import { t } from '../textManager.js';
import {
  activeTradeoffs,
  foldTradeoffs,
  gamble,
  tradeoffBlow,
  tradeoffCost,
  tradeoffLeech,
  tradeoffSpell,
} from './tradeoffs.js';
import { oathHealthLess, tradeoffChips, tradeoffTaken } from './tradeoffPowers.js';
import { recoverHurt, supportChips, supportTaken, wardTaken } from './supportGuards.js';
import { strikeSupport, wearyingStrike } from './supportPowers.js';
import { blowMight, elementTimes, spellMight } from './damagePowers.js';
import { woundStrike } from './damageWounds.js';
import { gemHudChips } from '../specialGems/gemChips.js';
import { strikeGems } from '../specialGems/strikeGems.js';
import { apartOnGround, elementShare, near } from './foeReach.js';
import { weakenFoe } from '../../combat/supportGuard.js';
import { lineWorth, slayerShare, THORNS_SHARE_MOST, WELLSPRING_MOST } from './lineWorth.js'; // what a line's points pay

/** All the focus a wearer's pieces sum to, at most (%). */
export const FOCUS_CAP = 30;
/** LOOT5: all the loot takes off a spell's magicka, focus and powers together, at most (%). */
export const SPELL_CUT_MOST = 50;
/** CAST-SPEED: all the casting speed a wearer's pieces sum to, at most (%). */
export const CAST_SPEED_CAP = 30;
/** BAL7 (bible/05-Combat/Balance-Arc.md section 13): all the leech a weapon's lines and gems sum to, at most (%) - the
 *  top of a Legendary line's band. Summed uncapped, an Exalted line and a Perfect Emerald healed 17% of
 *  every landed blow, and the heal grew with every point of offence: the measured kit without a guard went from 6.6
 *  Ancient Liches in a Dragon's Den before it fell to 49.7. */
export const LEECH_CAP = 10;
// BAL9c's two caps, in their one home (AUDIT POTION-MIGHT D8 - systems/powerBlows.js): the account's judge reads them
import { POTENCY_CAP, SPELL_POWER_MOST } from '../powerBlows.js';
export { POTENCY_CAP, SPELL_POWER_MOST };

/** My own powers: the local player's, or a player's record a game server rolls from (ownPowers.js). */
const mine = ownPowers;
/** Whether this module's memory (a stack, a count, a mark, a recovery) is this entity's now. */
const here = memoryHeldFor;
/** The blow powers that read this module's memory: none rides the blow of a record whose own is not in its place. */
const KEPT_HERE = new Set(['flow', 'firstblood', 'toll', 'undertow']);
/** Whether it is night in the sky over this entity: a record's by the shared sky, as a game server has no page's clock. */
const nightOver = (e) => isNight(servedRecord(e) ? skyClassicMinutes(Date.now()) : skyMinutes());
/** A piece's valid lines of one kind - none with the switch off (off is DFU exactly). */
export function linesOf(item, id) {
  if (!lootRarityOn() || !Array.isArray(item?.affixes)) return [];
  return readLines(item).filter((a) => a?.id === id && validAffix(a)); // GEM1: a piece's gems as law 6 holds them (bible/06-Systems/Gem-Sockets.md)
}
/**
 * The leech of a weapon, or of a fist's wraps: its lines and gems summed, held to LEECH_CAP (%).
 * @param {any} held @returns {number}
 */
export const leechOf = (held) =>
  Math.min(
    LEECH_CAP,
    linesOf(held, 'leech').reduce((total, line) => total + line.value, 0),
  );
/** What MY entity wears - the equip table's pieces. */
export const wornPieces = (entity) => (entity ? countedPieces(equipTableOf(entity).filter(Boolean)) : []); // FOX-STACK: a Legendary's lines once
/** A kind's lines summed over everything worn, each at what it pays (lineWorth.js). */
export const wornSum = (entity, id) =>
  wornPieces(entity).reduce((n, it) => n + linesOf(it, id).reduce((m, a) => m + lineWorth(id, a.param, a.value), 0), 0);
/** The per cent of my maximum magicka the wellspring lines I wear give back on a kill, held to WELLSPRING_MOST (Soul
 *  Siphon's is the Legendary's own, beside it). */
export const wellspringOf = (entity) => Math.min(WELLSPRING_MOST, wornSum(entity, 'wellspring'));

/** The kind of foe a slayer's edge reads - DFU's own four groups (FormulaHelper.GetEnemyGroup): a class foe (the Human
 *  affinity) a humanoid, a monster by its career (a vampire undead, a dragonling an animal, an orc a humanoid); an
 *  atronach, the horse and a player none. */
export function foeGroup(target) {
  if (!target || target.isPlayer) return null;
  if (target.affinity === 'Human') return 'humanoid';
  const g = enemyEntityGroup(target.careerIndex);
  return g === ENEMY_GROUPS.Undead
    ? 'undead'
    : g === ENEMY_GROUPS.Daedra
      ? 'daedra'
      : g === ENEMY_GROUPS.Humanoid
        ? 'humanoid'
        : g === ENEMY_GROUPS.Animals
          ? 'animal'
          : null;
}
// ── the session's memory ───────────────────────────────────────────
/** @type {WeakMap<object, number>} */
let _carry = new WeakMap(); // a weapon's (or my fists') per-cent fraction, carried to its next blow
// SERPENT-SET: the heal (and the leech's fraction it carries) is systems/playerHeal.js's - the serpent's Shed Skin heals
// through it too, and sigilSetPowers.js, which this file reads the blow's law out of, may not import this file
/** A per-cent share of a blow, the fraction carried on its weapon (the sets' own law, sigilSetPowers.js setBlow) - kept
 *  unless the blow is the Stats page's estimate (AUDIT MARTIAL L2 F7). */
function shareOf(key, damage, pct, keep = true) {
  const exact = (damage * pct) / 100 + (_carry.get(key) ?? 0);
  const more = Math.floor(exact + 1e-9);
  if (keep) _carry.set(key, Math.max(0, exact - more));
  return more;
}

// ── LOOT5: the powers' memory, clock, chance and voice ─────────────
let _now = () => performance.now() / 1000;
let _rand = Math.random;
const freshState = () => ({
  bedrock: 0,
  bedrockUntil: 0, // Bedrock
  charges: 0, // Dawnward
  vigilReady: 0,
  graceReady: 0,
  hasteReady: 0,
  mendingReady: 0, // Titan's Mending's recovery
  mendingRounds: 0, // its rounds still to heal
  mendingEach: 0, // the health each of them gives
  foeHitLanded: false, // the hurt the door opened on is a foe's hit (lootLanded), for Titan's Mending
  graceHeal: 0,
  spireHeld: new Map(), // EG-ZH: a death save spent in an Elite Breach, `key -> the breach`, held to its next Redoubt
  recovering: new Set(), // the recoveries whose "ready again" is still to be said
});
let _s = freshState();
/** @type {WeakMap<object, number>} */
let _hexed = new WeakMap(); // a foe's entity -> until when its blows are hexed
/**
 * What a player's landed blows leave for their next ones, one player's memory. `flow` and `flowUntil` are Way of the
 * Sword's stacks and when they run out. `tolls` counts each tolling weapon's landed shots since its last toll, and
 * `lastToll` is the last foe such a shot landed on, when, and by what. `struck` are the foes the blows have landed on,
 * for First Blood. `undertow` is each foe's own stacks, until when they hold and when the last landed, for the heal of
 * its kill. `broadside` is each foe's mark: the pistol that called it, how much the answer strikes harder, until when.
 * `counterReady` says a shield blocked a foe's blow since the last landed one, for Shield Counter.
 */
const freshBlows = () => ({
  flow: 0,
  flowUntil: 0,
  tolls: /** @type {Map<string | object, number>} */ (new Map()),
  lastToll: /** @type {{ foe: object, at: number, weapon?: any } | null} */ (null),
  struck: /** @type {WeakSet<object>} */ (new WeakSet()),
  undertow: /** @type {WeakMap<object, { n: number, until: number, at: number }>} */ (new WeakMap()),
  broadside: /** @type {WeakMap<object, { by: string | object, pct: number, until: number }>} */ (new WeakMap()),
  counterReady: false,
});
let _blows = freshBlows();
/** One game-server seat's memory of its blows, as the page keeps its player's. */
export const lootSeatMemory = freshBlows;
/** Runs `fn`, a game server's roll on a seat's record, with that seat's `memory` in place. Answers what `fn` answers. */
export function asLootSeat(memory, fn) {
  const was = _blows;
  _blows = memory;
  try {
    return fn();
  } finally {
    _blows = was;
  }
}
/** A foe's blow at `entity` was blocked by its shield, here or on a game server: Shield Counter waits for the next hit. */
export function lootBlocked(entity) {
  if (here(entity)) _blows.counterReady = true;
}
/** What Shield Counter adds to the next hit, in per cent: nothing until a shield has blocked. */
const counterNow = (entity) => (here(entity) && _blows.counterReady ? entityMight(entity, 'shieldCounter') : 0);
/** A piece as its counts are kept: by its id, since a record read again holds the same piece in a new object. */
const pieceKey = (item) => item?.uid ?? item;
/** GILDED2: a foe's Undertow stacks now - none once the tide lets it go (AUDIT WORLD-REWARDS B4). */
const undertowStacks = (foe, now) => {
  const u = _blows.undertow.get(foe);
  return u && now < u.until ? u.n : 0;
};
/** GILDED1: THE HOUR TOLLS - is this weapon's next landed shot its toll? Its landed shots are counted on the strike
 *  (lootStrikeKept, after the blow), so the blow asks before the count moves: shots one and two ring nothing, the third tolls. */
const tollDue = (weapon, p) => !!weapon && (_blows.tolls.get(pieceKey(weapon)) ?? 0) === p.every - 1;
/** GILDED1: how long after its shot landed a foe's fall is the shot's - a kill is told the frame its health ran out,
 *  which is the strike's own frame or the next; a second is a generous bound that a later blow of anything else
 *  replaces (the record is the last landed shot's). */
export const TOLL_REFUND_S = 1;
let _say = (line) => {
  hudText(line);
};
/** The host's voice for a power's line (the HUD's own door by default). */
export function setLootPowersVoice({ say = null } = {}) {
  if (typeof say === 'function') _say = say;
}
/** A change the home told, said as the Tribute it paid on a kill, where it paid one (systems/spoilHome.js). @param {any} ch */
export function lootTributeTold(ch) {
  const g = tributeOfChange(ch);
  if (g > 0) say(`Tribute: ${g} gold.`);
}
const say = (line) => {
  try {
    _say(line);
  } catch {
    /* a line is not the power's problem */
  }
};

/** The power ids a piece carries: a Legendary's own record, (LOOT10) a Rare's imprint and (GILDED1) a Gilded record's -
 *  none on anything else. */
const powerIds = powerIdsOf; // lootRarity.js's one reading
/** Every power MY entity's worn pieces carry - `[{ id, power, item }]`, ONE entry an id (a power counts once): a
 *  Legendary's own record, and (LOOT10) a Rare's imprint. None for anyone but me, with the switch off, or in a duel. */
export function wornPowers(entity) {
  if (!mine(entity) || !lootRarityOn() || setsDueling()) return [];
  const out = [];
  const seen = new Set();
  for (const it of wornPieces(entity)) {
    for (const id of powerIds(it)) {
      if (typeof id !== 'string' || seen.has(id)) continue;
      const power = powerOf(id);
      if (!power) continue;
      seen.add(id);
      out.push({ id, power, item: it });
    }
  }
  return out;
}
/** The first worn power of a kind, or null. */
export const powerKind = (entity, kind) => wornPowers(entity).find((p) => p.power.kind === kind)?.power ?? null;
const isWeapon = (it) => it?.group === 'Weapons';
/** The powers that ride THIS blow: a weapon's only when it is the one that struck - or the weapon that struck carries
 *  the same power (AUDIT LOOT F4: a Legendary in one hand and a Rare imprinted with its power in the other are one entry,
 *  its piece the first the table lists, and the other's blows rode nothing); armour's and jewellery's always. */
const blowPowers = (entity, weapon) =>
  wornPowers(entity).filter(
    (p) =>
      (!isWeapon(p.item) || p.item === weapon || (!!weapon && powerIds(weapon).includes(p.id))) &&
      (here(entity) || !KEPT_HERE.has(p.power.kind)),
  );
/** A body's share of its health: the one law (combat/healthShare.js - FIELD BUGS 2026-10-18f RELAY-SHARE: a body the relay
 *  runs reads the relay's word, where its stand-in's placeholder read whole and Sweet Mother's Kiss and Serpent's Kiss's
 *  double never fired on any of them); a body whose word says nothing reads whole, so no "under" power fires on it. */
const share = (e) => healthShare(e) ?? 1;
const ranged = (w) => !!w && weaponSkillUsed(w.templateIndex) === SKILLS.Archery;
export const flowStacks = (now = _now()) => (now < _blows.flowUntil ? _blows.flow : 0);
export const bedrockStacks = (now = _now()) => (now < _s.bedrockUntil ? _s.bedrock : 0);
const hexed = (foe, now = _now()) => !!foe && now < (_hexed.get(foe) ?? 0);
/** Restore MY magicka, the fraction carried, never past its maximum. */
const gainMana = manaMine; // SCHOOLS3: the one magicka gift, moved to playerHeal.js beside the one heal

// ── the blow: elemental, slayer ─────────────────────────────────────
/**
 * MY weapon's blow at a foe: the slayer's per cents of its kind, taken of the whole blow with the fraction carried, and
 * the elemental's flat sear, each of the weapon IN HAND alone. Nothing for a miss, a blow at a player (a duel), a peer's
 * blow resolved here, a foe's, or the Warden's ward.
 */
export function lootBlow(weapon, damage, attacker, target, info) {
  if (!(damage > 0) || !mine(attacker) || !target || target.isPlayer || target.warded) return damage;
  let out = damage;
  const group = foeGroup(target);
  let pct = 0,
    flat = 0;
  const held = weapon ?? info?.wraps ?? null; // HAND-WRAPS: a fist's blow carries its wraps' lines and powers (combat/formulas.js)
  for (const a of linesOf(held, 'slayer')) if (a.param === group) pct += slayerShare(a.param, a.value);
  for (const a of linesOf(held, 'elemental'))
    flat += Math.floor(a.value * elementShare(target, a.param) * elementTimes(attacker, a.param));
  // LOOT5: the powers that ride this blow
  const now = _now();
  // KETCH: BROADSIDE'S ANSWER - a foe the Ketchmaster's Word marked takes the other hand's next blow harder, whatever that
  // hand holds (the mark is the gilded pistol's; the answering weapon carries no power of it), and the mark is spent by a
  // blow that lands (an estimate spends nothing)
  const mark = here(attacker) ? _blows.broadside.get(target) : null;
  if (mark && now < mark.until && pieceKey(held) !== mark.by) {
    pct += mark.pct;
    if (!info?.estimate) _blows.broadside.delete(target);
  }
  for (const { power: p } of blowPowers(attacker, held)) {
    switch (p.kind) {
      case 'bane':
        if (target.affinity !== 'Human' && p.foes.includes(target.careerIndex)) pct += p.pct;
        break; // a class foe's career index is its class's, never a monster's
      case 'unaware':
        if (info?.unaware) pct += p.pct;
        break;
      case 'sanctified':
        if (group === p.group) pct += p.pct;
        break;
      case 'flow':
        pct += p.pct * flowStacks(now);
        break;
      case 'venom':
        flat += Math.floor(
          p.flat * (share(target) < 0.5 ? 2 : 1) * elementShare(target, 'poison') * elementTimes(attacker, 'poison'),
        );
        break;
      case 'brand':
        flat += Math.floor(p.flat * elementShare(target, p.element) * elementTimes(attacker, p.element));
        break; // Retribution's Call: its element on every blow, as an elemental line past the band's top
      case 'moon':
        if (nightOver(attacker)) pct += p.pct + (group === 'animal' ? p.beast : 0);
        break;
      case 'rage':
        if (share(attacker) < p.below / 100) pct += p.pct;
        break;
      case 'execute':
        if (share(target) < p.below / 100) pct += p.pct;
        break;
      case 'firstblood':
        if (!_blows.struck.has(target)) pct += p.pct;
        break;
      case 'undertow':
        pct += p.pct * undertowStacks(target, now);
        break; // GILDED2: the blows landed on this foe before (counted to its max at the strike)
      default:
        break;
    }
  }
  pct += tradeoffBlow(attacker) + blowMight(attacker, held) + counterNow(attacker);
  if (pct > 0) pct = blowRoom(pct, 'loot'); // POWER-CEILING: the loot's room under the blow's one product
  if (pct > 0) out += shareOf(held ?? attacker, damage, pct, !info?.estimate);
  return out + flat;
}

// ── the strike: leech ───────────────────────────────────────────────
/** Whether my blow that landed on `target` for `damage` answers my loot: my own blow, one that took health, at a foe. */
const lootAnswersStrike = (attacker, target, damage) =>
  // AUDIT WORLD-REWARDS B3: nor a blow the Warden's ward turns - a melee swing's strike is told before the court turns it
  // (dungeonContext.js swingOnBoss), and lootBlow already refuses a warded foe: nothing landed, so nothing answers it
  here(attacker) && damage > 0 && !!target && !target.isPlayer && !target.warded;
/**
 * GILDED1: THE HOUR TOLLS ON THE WHOLE BLOW - a tolling weapon's due shot at `damage`, all of it the power's per cent
 * more: its critical strike, its backstab and what armour left of it. Outside the blow's one ceiling, as it adds to no
 * other power's share. Then the Gambler's roll of any hit, a fist's too.
 * @param {any} weapon null for a fist @param {number} damage @param {any} attacker @param {any} target
 */
export function lootWholeBlow(weapon, damage, attacker, target) {
  if (!lootAnswersStrike(attacker, target, damage)) return damage;
  let whole = damage;
  for (const { power: p } of weapon ? blowPowers(attacker, weapon) : []) {
    if (p.kind === 'toll' && tollDue(weapon, p)) whole += Math.round((damage * p.pct) / 100);
  }
  const swing = gamble(attacker, _rand);
  return swing === 1 ? whole : Math.max(1, Math.round(whole * swing));
}
/**
 * What a blow of mine that landed gives me by my loot: the leech's share of its damage as health, and each Arcane
 * Conduit's magicka for a blow that counts whole. The page's own blow gives it here (lootStrike), and so does a blow a
 * game server rolled and landed (systems/servedStrikeGifts.js), which never reached the formula's listeners.
 * @param {any} attacker @param {any} target @param {number} damage @param {any} weapon null for a fist
 * @param {{ wraps?: any, blow?: boolean, strike?: object }|null} [info] a fist's wraps, whether the blow counts whole,
 *   and what stands for the strike (lifeSteal.js)
 */
export function lootStrikeGifts(attacker, target, damage, weapon, info = null) {
  if (!lootAnswersStrike(attacker, target, damage)) return;
  const held = weapon ?? info?.wraps ?? null; // HAND-WRAPS: a fist's blow carries its wraps' leech and powers ('fists' stays the bare blow's)
  stealLife(attacker, (damage * leechOf(held) * tradeoffLeech(attacker)) / 100, info?.strike);
  // A charge a power takes per blow comes only from a blow that counts whole: an off-hand blow counts its share of the
  // time (formulas.js `blow`), so a pair charges Conduit as its damage edge allows, not its blow rate
  if (info?.blow === false) return;
  for (const { power } of blowPowers(attacker, held)) if (power.kind === 'conduit') gainMana(attacker, power.mana);
}

/** MY blow, LANDED (formulas.js registerPlayerStrikeListener - the final damage at a foe): its gifts (lootStrikeGifts),
 *  what it leaves for my next blows (lootStrikeKept) and what lands beside it (lootFollowUps). */
export function lootStrike(attacker, target, damage, weapon, info = null) {
  if (!lootAnswersStrike(attacker, target, damage)) return;
  lootStrikeGifts(attacker, target, damage, weapon, info);
  lootStrikeKept(attacker, target, damage, weapon, info);
  lootFollowUps(attacker, target, damage, weapon, info);
}

/**
 * What a blow of mine that landed leaves for my next ones: Flow's stack, the toll's count, the Undertow's stack, the
 * Broadside's mark, and that this foe was struck. The page's own blow leaves it here, and so does a blow a game server
 * rolled: on the page from its verdict, and on the server in the seat's own memory (game-server/src/seatRolls.js).
 * @param {any} attacker @param {any} target @param {number} damage @param {any} weapon null for a fist
 * @param {{ wraps?: any, blow?: boolean }|null} [info] a fist's wraps, and whether the blow counts whole
 */
export function lootStrikeKept(attacker, target, damage, weapon, info = null) {
  if (!lootAnswersStrike(attacker, target, damage)) return;
  const held = weapon ?? info?.wraps ?? null;
  // LOOT5: the powers that answer a blow that landed. TWO-HANDS (AUDIT 2): a charge a power takes per blow - Flow's
  // stack, the Undertow's stack - only from a blow that counts whole (formulas.js `blow`:
  // an off-hand blow counts DUAL.OFF_DAMAGE of the time), so a pair charges them as its damage edge allows, not its blow
  // rate; the shares of the damage (a leech, a chain, an echo) already ride the blow's own damage
  const now = _now();
  const whole = info?.blow !== false;
  for (const { power: p } of blowPowers(attacker, held)) {
    switch (p.kind) {
      case 'flow':
        if (whole) {
          _blows.flow = Math.min(p.max, flowStacks(now) + 1);
          _blows.flowUntil = now + p.seconds;
        }
        break;
      case 'toll':
        if (held) {
          _blows.tolls.set(pieceKey(held), ((_blows.tolls.get(pieceKey(held)) ?? 0) + 1) % p.every);
          _blows.lastToll = { foe: target, at: now, weapon: held };
        }
        break; // GILDED1
      case 'undertow':
        if (held && whole)
          _blows.undertow.set(target, {
            n: Math.min(p.max, undertowStacks(target, now) + 1),
            until: now + p.seconds,
            at: now,
          });
        break; // GILDED2
      case 'broadside':
        if (ranged(held)) _blows.broadside.set(target, { by: pieceKey(held), pct: p.pct, until: now + p.seconds });
        break; // KETCH: the Ketchmaster's Word calls the mark
      default:
        break;
    }
  }
  _blows.struck.add(target); // First Blood: the foe's first landed blow was this one
  _blows.counterReady = false;
  const weakening = whole ? strikeSupport(held, 'weakening') : 0;
  if (weakening > 0) weakenFoe(target, weakening);
}

/** The powers whose share of a landed blow lands again, on the struck foe or on its neighbours: Many Endings, Open
 *  Hand, Chain Lightning, Earthshaker, Dragonfire and Hammerfall, a short blade's own follow-up hits, the fatigue a
 *  Wearying weapon drains, the wounds and the explosion of the damage affixes (damageWounds.js), and what the special
 *  gems set off (specialGems/strikeGems.js). A game server rolls them on a blow it rolled, from the seat's record, with
 *  its room as the door. The page rolls them on its own. */
export function lootFollowUps(attacker, target, damage, weapon, info = null) {
  if (!mine(attacker) || !(damage > 0) || !target || target.isPlayer || target.warded) return;
  for (const amount of shortBladeFollowUps(attacker, weapon, damage)) again(target, amount, shortBladeFollowUpWord());
  const held = weapon ?? info?.wraps ?? null;
  if (info?.blow !== false) wearyingStrike(held, target);
  woundStrike(attacker, target, damage, held, info, _rand);
  for (const { power: p } of blowPowers(attacker, held)) {
    switch (p.kind) {
      case 'chain':
        if (ranged(held)) arc(target, (damage * p.share) / 100, p.metres, p.name);
        break;
      case 'quake':
        if (held && !ranged(held)) quake(target, (damage * p.share) / 100, p.metres, p.name);
        break;
      case 'echo':
        if (_rand() * 100 < p.chance) again(target, damage, p.name);
        break;
      case 'fists':
        if (!weapon) again(target, (damage * p.share) / 100, p.name);
        break; // BAL7: for half (the record's share)
      case 'dragonfire':
        if (held && foeGroup(target) === p.group)
          dragonfire(target, (damage * p.share) / 100, p.metres, p.group, p.name);
        break; // GILDED2
      case 'hammerfall':
        if (ranged(held)) ring(target, (damage * p.share) / 100, p.metres, p.name);
        break; // KETCH: Volendrung's Echo - the shot rings on
      default:
        break;
    }
  }
  strikeGems(attacker, target, damage, held, info, _rand);
}

// ── LOOT5: a blow's reach past the one it struck ────────────────────
const recordOf = (door, entity) => door?.foes().find((f) => f.entity === entity) ?? null;
/** The struck foe takes the blow again (Many Endings, Open Hand) - through its own pool's door - and its number rises,
 *  tagged `word` (the power's name). */
function again(target, damage, word) {
  const door = playerDoor();
  const f = recordOf(door, target);
  const n = Math.max(1, Math.round(damage));
  if (!f?.dead) showFollowUp(n, word, target); // FIELD BUGS 2026-10-15e ROSE-SEEN: the HUD showed the first blow alone; FIELD BUGS 2026-10-20f LANDED-WORD: never a claim on a body whose room says what lands
  if (f) {
    if (!f.dead) door.hurtFoe(f, n, word);
    return;
  }
  oweFoe(target, n); // FIELD BUGS 2026-10-12g OPEN-HAND: a body the relay runs (the gate's Warden) - its host's claim carries it
}
/** FIELD BUGS 2026-10-19f CHAIN-SEEN: A BLOW'S REACH LANDS ON ANOTHER FOE (Chain Lightning's arc, Earthshaker's quake,
 *  Dragonfire's burst) - through its own pool's door, which runs no formula, so HN1's seam never hears it: its number
 *  rises, tagged `word` (the power's name), as again()'s follow-up does (ROSE-SEEN). `f` a living record of the door's. */
function reachOn(door, f, n, word) {
  showFollowUp(n, word);
  door.hurtFoe(f, n, word);
}
/** Chain Lightning: the nearest other foe within `metres` of the struck one takes `amount` as shock - its number risen. */
function arc(target, amount, metres, word) {
  const door = playerDoor();
  const struck = recordOf(door, target);
  if (!struck?.ai?.feet || !(amount > 0)) return;
  let best = null,
    bestD = metres;
  for (const f of near(door, struck.ai.feet, metres, target)) {
    const d = apartOnGround(f.ai.feet, struck.ai.feet);
    if (d <= bestD) {
      best = f;
      bestD = d;
    }
  }
  const n = best ? Math.floor(amount * elementShare(best.entity, 'shock')) : 0;
  if (best && n > 0) reachOn(door, best, n, word); // FIELD BUGS 2026-10-19f CHAIN-SEEN: the arc said nothing - no number, no word
}
/** GILDED2: Dragonfire - the struck one takes `amount` again, and every other foe of `group` within `metres` of it as much, no
 *  element's share of it: Akatosh's fire, which no Daedra resists. AUDIT WORLD-REWARDS B1: the struck one's burn goes as
 *  Many Endings' echo does (again - through its record, or OWED to the claim a body the relay runs sends, the relay's caps
 *  deciding); the burst is Earthshaker's reach (near) over one kind of foe, and reaches only the foes the world runs - a
 *  body the relay runs has no record, and no other is in reach of it (the gate's court, an Elite Gate's legion). */
function dragonfire(target, amount, metres, group, word) {
  if (!(amount > 0)) return;
  again(target, amount, word); // FIELD BUGS 2026-10-19f CHAIN-SEEN: its number tagged with its name, as Many Endings' is
  const door = playerDoor();
  const struck = recordOf(door, target);
  if (!struck?.ai?.feet) return;
  for (const f of near(door, struck.ai.feet, metres, target))
    if (foeGroup(f.entity) === group) reachOn(door, f, Math.max(1, Math.round(amount)), word); // CHAIN-SEEN
}
/** KETCH: Hammerfall - every other foe within `metres` of the struck one takes `amount` as shock (its resistance's share of
 *  it), each its number risen: Earthshaker's reach on a shot, in the shot's own element. */
function ring(target, amount, metres, word) {
  const door = playerDoor();
  const struck = recordOf(door, target);
  if (!struck?.ai?.feet || !(amount > 0)) return;
  for (const f of near(door, struck.ai.feet, metres, target)) {
    const n = Math.floor(amount * elementShare(f.entity, 'shock'));
    if (n > 0) reachOn(door, f, n, word); // CHAIN-SEEN
  }
}
/** Earthshaker: every other foe within `metres` of the struck one takes `amount` - each its number risen. */
function quake(target, amount, metres, word) {
  const door = playerDoor();
  const struck = recordOf(door, target);
  if (!struck?.ai?.feet || !(amount > 0)) return;
  for (const f of near(door, struck.ai.feet, metres, target)) reachOn(door, f, Math.max(1, Math.round(amount)), word); // CHAIN-SEEN
}

// ── a foe's blow landed: thorns ────────────────────────────────────
/** A FOE'S BLOW TOOK MY HEALTH (sigilSetPowers.js registerPlayerBlowLanded): the thorns I wear, summed under the cap,
 *  back to the foe that struck - through its own pool's door (systems/playerDoor.js), never its last point (BAL5: the
 *  kill is mine to take, never the thorns'). */
export function lootLanded(entity, attacker, took, served = false, armourTimes = 1) {
  if (!here(entity) || !(took > 0) || !attacker || attacker.isPlayer) return;
  _s.foeHitLanded = true;
  // LOOT5: the powers a landed blow arms - Dawnward's charge, Bedrock's stack, the Hex on the foe that struck
  const now = _now();
  for (const { power: p } of wornPowers(entity)) {
    if (p.kind === 'dawnward') _s.charges = Math.min(p.charges, _s.charges + 1);
    else if (p.kind === 'bedrock') {
      _s.bedrock = Math.min(p.max, bedrockStacks(now) + 1);
      _s.bedrockUntil = now + p.seconds;
    } else if (p.kind === 'hex') _hexed.set(attacker, now + p.seconds);
  }
  // a blow a game server rolled is paid back there, from the same thorns
  if (!served) lootThorns(entity, attacker, took * armourTimes);
}
/** The thorns `entity` wears, summed under THORNS_SHARE_MOST: that share of `hit`, the foe's blow as it was before
 *  armour, back to the foe through the door, never its last point. Rolled where the foe's blow was rolled: on the page,
 *  or on a game server from the record. */
export function lootThorns(entity, attacker, hit) {
  if (!mine(entity) || !attacker || attacker.isPlayer || !(hit > 0)) return;
  const share = Math.min(THORNS_SHARE_MOST, wornSum(entity, 'thorns'));
  if (share <= 0) return;
  const n = Math.max(1, Math.round((hit * share) / 100));
  const door = playerDoor();
  const f = door?.foes().find((x) => x.entity === attacker);
  const back = f && !f.dead ? paidBack(f, n) : 0;
  if (back > 0) door.hurtFoe(f, back);
}

// ── LOOT5: the damage I take ────────────────────────────────────────
/** MY damage door's modifier (before a Shield spell's pool): a FOE'S BLOW turned aside whole - Dawnward's five charges,
 *  the Raven's evasion - then lessened by its Hex, by Bedrock's stacks, by Bulwark's points (never under 1); ANY hurt
 *  lessened by the Last Stand under its line. A fall or a poison is no blow (`pendingPlayerBlow` - the sets' own law of
 *  one). The worn guards and the trade-offs come after the powers (supportGuards.js, tradeoffPowers.js), and the ward
 *  takes what is left. */
export function lootDamageMod(entity, dmg) {
  if (!here(entity) || !(dmg > 0)) return dmg;
  const left = powersDamageMod(entity, dmg);
  if (!(left > 0)) return left;
  const guarded = supportTaken(entity, left);
  const taken = activeTradeoffs(entity).length ? tradeoffTaken(entity, guarded) : guarded;
  return wardTaken(entity, taken === left ? left : Math.max(1, Math.round(taken)));
}
/** The powers' part of it (lootDamageMod). */
function powersDamageMod(entity, dmg) {
  const powers = wornPowers(entity);
  if (!powers.length) return dmg;
  const blow = pendingPlayerBlow();
  const now = _now();
  const kind = (k) => powers.find((p) => p.power.kind === k)?.power ?? null;
  if (blow) {
    const dawn = kind('dawnward');
    if (dawn && _s.charges >= dawn.charges) {
      _s.charges = 0;
      say('Dawnward turns the blow aside.');
      return 0;
    }
    const raven = kind('evade');
    if (raven && doorRoll('lootPowers', _rand) * 100 < raven.chance) {
      say('You evade the blow.');
      return 0;
    }
  }
  let d = dmg;
  const hex = kind('hex');
  if (blow && hex && hexed(blow.attacker, now)) d *= 1 - guardRoom(hex.less, 'loot') / 100; // POWER-CEILING: each share asks the guards' room
  const bed = kind('bedrock');
  if (blow && bed) d *= 1 - guardRoom(bed.less * bedrockStacks(now), 'loot') / 100;
  const wall = kind('bulwark');
  if (blow && wall) d = Math.max(1, d - wall.less);
  const last = kind('laststand');
  if (last && share(entity) < last.below / 100) d *= 1 - guardRoom(last.less, 'loot') / 100;
  return Math.max(dmg > 0 && d > 0 ? 1 : 0, Math.round(d));
}
// ── EG-ZH: THE SPIRE'S RECOVERY ────────────────────────────────────
// Elite-Gates.md section 15, "Death saves": Divine Grace and the Ghost-King's Vigil are no timers in an Elite Breach - as
// timers they would hand out a fresh life every few minutes. Each spent in an `eg:` room is HELD to the next Redoubt taken
// (the sets' law, systems/sigil/sigilSetPowers.js spireHold - the same host word, `spireRoomNow`), its chip reading "Redoubt";
// the Redoubt recovers both, held or still on a timer. The hold is that breach's: out of it, or in another, the power's
// own timer governs again.
/** The two powers the Spire holds, by their READY field. */
export const LOOT_SPIRE_SAVES = Object.freeze({ grace: 'graceReady', vigil: 'vigilReady' });
/** A death save just spent: held to the next Redoubt when it was spent in a breach. */
function lootSpireHold(k) {
  const room = spireRoomNow();
  if (room != null) _s.spireHeld.set(k, room);
  else _s.spireHeld.delete(k);
}
/** Is this power held to a Redoubt now - spent in the breach the player still stands in? */
export function lootSpireHeld(k) {
  const room = _s.spireHeld.get(k);
  return room !== undefined && room === spireRoomNow();
}
/** The Redoubt taken (systems/sigil/sigilSetPowers.js spireRedoubtTaken's door): both recover at once, and the next round says so. */
function lootRedoubtTaken() {
  for (const field of Object.values(LOOT_SPIRE_SAVES)) _s[field] = 0;
  _s.spireHeld.clear();
}

/** DIVINE GRACE: damage that would kill me leaves me standing (the door sets me at 1), healed a share once the hurt is
 *  told; then it must recover - in the Spire, at its next Redoubt (EG-ZH). */
export function lootDeathSave(entity) {
  const p = powerKind(entity, 'grace');
  if (!p) return false;
  const now = _now();
  if (now < _s.graceReady || lootSpireHeld('grace')) return false; // EG-ZH: and in the Spire, not before its next Redoubt
  _s.graceReady = now + p.recover;
  _s.graceHeal = p.heal;
  _s.recovering.add('grace');
  lootSpireHold('grace');
  say('Divine Grace! The Nine will not let you fall.');
  return true;
}
/** A HURT LANDED on me (told after it): Divine Grace's heal, after the door left me at 1; Titan's Mending when an
 *  enemy hit takes its share; the Ghost-King's Vigil when a hurt takes me under its line. */
export function lootHurt(entity, { before, after, saved = false }) {
  const foeHit = foeHitTold();
  _s.foeHitLanded = false;
  if (!here(entity)) return;
  const max = entity.maxHealth;
  if (_s.graceHeal > 0) {
    healMine(entity, (max * _s.graceHeal) / 100);
    _s.graceHeal = 0;
  }
  if (foeHit) mendingHurt(entity, before - after, after, saved);
  recoverHurt(entity, before - after, saved, foeHit);
  const v = powerKind(entity, 'vigil');
  // AUDIT SD II (L5 F7): nor a killing blow a death save turned aside (`saved` - AUDIT 625 P1's law for Shed Skin): The
  // Hour Turns (and Unbroken, and Divine Grace) left 1 and healed, and the Vigil healed again on top and spent its
  // minute on a death that never happened. Divine Grace's own heal, above, stays
  if (!v || !(max > 0) || !(after > 0) || saved) return;
  const line = (max * v.below) / 100;
  if (!(before >= line && after < line)) return;
  const now = _now();
  if (now < _s.vigilReady || lootSpireHeld('vigil')) return; // EG-ZH: and in the Spire, not before its next Redoubt
  _s.vigilReady = now + v.recover;
  _s.recovering.add('vigil');
  lootSpireHold('vigil');
  healMine(entity, (max * v.heal) / 100);
  say("The Ghost-King's Vigil. You are not alone on the field.");
}

// ── Titan's Mending (titansMending.js) ──────────────────────────────
/** The damage door opened on a new hurt: no foe's hit is noted for it yet. */
function lootDoorOpen() {
  _s.foeHitLanded = false;
}
/**
 * Whether the hurt being told is a foe's hit. The sets' hurt listener takes the blow's mark and tells lootLanded, and
 * the two modules import each other, so either listener may run first: the mark while it stands, else the note.
 */
function foeHitTold() {
  const blow = pendingPlayerBlow();
  return blow ? !blow.attacker?.isPlayer : _s.foeHitLanded;
}
/**
 * An enemy hit that took `took` of my health and left me `after`: Titan's Mending wakes when it took the power's share,
 * off its recovery. A killing blow a death save turned aside wakes nothing, as it wakes no Vigil. A player's hit is no
 * enemy hit (lootLanded). While a game server counts my health it runs the power on its own count
 * (game-server/src/seatMending.js), so the page does not.
 */
function mendingHurt(entity, took, after, saved) {
  const power = powerKind(entity, MENDING_KIND);
  if (!power || saved || !(after > 0) || healthCountedByServer()) return;
  const now = _now();
  if (now < _s.mendingReady || !mendingWakes(power, took, entity.maxHealth)) return;
  mendingWoke(power, now);
  _s.mendingRounds = power.rounds;
  _s.mendingEach = mendingRoundHeal(power, entity.maxHealth);
}
/** Titan's Mending woke at `now`, on the page's own hit or on the server's first round: its recovery runs, the HUD
 *  shows it, and the power says so. */
function mendingWoke(power, now) {
  _s.mendingReady = now + power.recover;
  _s.recovering.add(MENDING_KIND);
  say(t('loot.say.titansMending', "Titan's Mending. Your wounds begin to close."));
}
/** One magic round of a Titan's Mending the page woke: its heal while I stand and no game server counts my health. */
function mendingRound(entity) {
  _s.mendingRounds--;
  if (!(entity.health > 0) || healthCountedByServer()) {
    _s.mendingRounds = 0;
    return;
  }
  healMine(entity, _s.mendingEach);
}
/**
 * A round of Titan's Mending a game server sent with its heal (scenes/gsMagicHost.js gain), which the frame lands
 * itself. The first round says the power woke and starts its recovery on the HUD, as the page's own hit would.
 * @param {any} entity the player @param {number} round the round of the power the heal is, from 1
 */
export function lootMendingHeard(entity, round) {
  const power = here(entity) ? powerKind(entity, MENDING_KIND) : null;
  if (power && round === 1) mendingWoke(power, _now());
}

/** The weapon whose tolling shot felled `foe`, once: the last such shot landed on it no more than TOLL_REFUND_S ago. Else null. */
function tollReturned(p, foe, now) {
  const last = _blows.lastToll;
  if (!p.refund || last?.foe !== foe || now - last.at > TOLL_REFUND_S) return null;
  _blows.lastToll = null;
  return last.weapon;
}
/**
 * Whether the fall of `foe` gives the player its shot back, as a game server counts the rounds of the seat's record
 * `me`: its page lays the round in the pack (lootKill). Asked with the seat's memory in place, once a kill.
 * @param {any} me @param {any} foe the felled foe's entity
 */
export const lootShotReturned = (me, foe) =>
  here(me) && wornPowers(me).some(({ power: p }) => p.kind === 'toll' && tollReturned(p, foe, _now()) !== null);

// ── LOOT5: a kill of mine ───────────────────────────────────────────
/** Courier's Haste: Fortify Speed (classic 9, subtype 6) for `rounds` magic rounds, a flat magnitude - one round more,
 *  as Eventide's, so it lasts what it says however the round falls. */
export const hasteBundle = (p) => ({
  name: "Courier's Haste",
  rangeType: 0,
  element: 4,
  effects: [
    {
      type: 9,
      subType: 6,
      durationBase: Math.max(1, p.rounds | 0) + 1,
      durationMod: 0,
      durationPerLevel: 1,
      chanceBase: 1,
      chanceMod: 1,
      chancePerLevel: 1,
      magnitudeBaseLow: p.speed,
      magnitudeBaseHigh: p.speed,
      magnitudeLevelBase: 0,
      magnitudeLevelHigh: 0,
      magnitudePerLevel: 1,
    },
  ],
});
/** MY KILL (playerKills.js - every pool's word that my own blow killed a foe): Sanctified's, Orc Rage's and (GILDED2) the Undertow's heal, Soul
 *  Siphon's magicka, Tribute's gold, Courier's Haste. */
export function lootKill(foe) {
  if (!foe || killNeverCounts(foe)) return;
  const door = playerDoor();
  const me = door?.player?.() ?? playerEntity;
  // BAL9c: the wellspring lines I wear - that share of my magicka back (Soul Siphon's own door)
  const well = mine(me) ? wellspringOf(me) : 0;
  if (well > 0 && me.maxMagicka > 0) gainMana(me, (me.maxMagicka * well) / 100);
  const powers = wornPowers(me);
  if (!powers.length) return;
  const now = _now();
  for (const { power: p } of powers) {
    switch (p.kind) {
      case 'sanctified':
        if (foeGroup(foe) === p.group) healMine(me, (me.maxHealth * p.heal) / 100);
        break;
      case 'rage':
        healMine(me, (me.maxHealth * p.heal) / 100);
        break;
      case 'siphon':
        gainMana(me, (me.maxMagicka * p.pct) / 100);
        break;
      case 'tribute': {
        // a home that holds the rules pays it on the game server's kill, and the page says what it told (lootTributeTold)
        if (tributeServed()) break;
        const g = sharedReward(p.gold * Math.max(1, foe.level | 0), packPayOf(foe.packPay));
        addGoldPieces(me, g, 'deed');
        say(`Tribute: ${g} gold.`);
        break;
      }
      case 'toll':
        if (Array.isArray(me?.items)) {
          const by = tollReturned(p, foe, now);
          if (by) addItem(me.items, isGunTemplate(by.templateIndex) ? createPellets(1) : bowDamageArrow());
        }
        break; // GILDED1: the felling shot back - GUNS-UNFOUND: the bow's arrow, a gun era's pellet
      case 'undertow': {
        const u = _blows.undertow.get(foe);
        if (u && now - u.at <= TOLL_REFUND_S) {
          healMine(me, (me.maxHealth * p.heal) / 100);
          _blows.undertow.delete(foe);
        }
        break;
      } // GILDED2: a foe it fells, the tide's heal - each its own (AUDIT WORLD-REWARDS B2)
      case 'haste':
        if (now >= _s.hasteReady && door?.castOnPlayer) {
          _s.hasteReady = now + p.recover;
          _s.recovering.add('haste');
          door.castOnPlayer(hasteBundle(p));
        }
        break;
      default:
        break;
    }
  }
}

// ── the cast: focus ─────────────────────────────────────────────────
/** LOOT15: a spell OF a school - every effect it carries that school's (a heal-and-burn is no Restoration spell). */
export const spellOfSchool = (spell, school) => {
  const fx = (spell?.effects ?? []).filter((e) => e && e.type > -1);
  return fx.length > 0 && fx.every((e) => effectSchool(e) === school);
};
/**
 * The per cent my worn armour adds to my spells' magicka now, less what the Unburdened I wear takes off. None in a fight
 * with a player, which has a cost of its own (combat/pvpArmourCasting.js), and none while the switch is off.
 * @param {any} entity @returns {number}
 */
export const wornArmourCost = (entity) =>
  mine(entity) && armourCostOn() && !playerInPvpFight()
    ? armourSpellCost(equipTableOf(entity), wornSum(entity, 'unburdened'))
    : 0;
/** MY spell's magicka: what my armour adds to it, then the focus I wear off that, summed under the cap, then
 *  Overchannel's price on what is left. */
export function lootCastCost(entity, sp, spell = null) {
  if (!mine(entity)) return sp;
  const armoured = sp * (1 + wornArmourCost(entity) / 100);
  let pct = Math.min(FOCUS_CAP, wornSum(entity, 'focus'));
  for (const { power: p } of wornPowers(entity)) {
    // LOOT5: the Direnni Staff wielded, the Archmage's Loop
    if (p.kind === 'conduit') pct += p.less;
    else if (p.kind === 'mastery')
      pct +=
        Number.isFinite(entity.magicka) && entity.maxMagicka > 0 && entity.magicka < entity.maxMagicka / 2
          ? p.low
          : p.less;
    else if (p.kind === 'school' && spellOfSchool(spell, p.school)) pct += p.less; // LOOT15: Stendarr's Mercy
  }
  pct = Math.min(SPELL_CUT_MOST, pct);
  return (pct > 0 ? (armoured * (100 - pct)) / 100 : armoured) * tradeoffCost(entity);
}

/** BAL9c: MY damage spell's power at a foe (systems/spell/spellPower.js spellPowerMult) - the potency lines I wear, summed under
 *  POTENCY_CAP, Overchannel's, its element's and Outnumbered's (damagePowers.js), and Arcane Surge while my magicka
 *  stands above its line; all under SPELL_POWER_MOST. */
export function lootSpellPower(entity, target, { element = null } = {}) {
  if (!mine(entity) || !target || target.isPlayer) return 0;
  let pct = Math.min(POTENCY_CAP, wornSum(entity, 'potency')) + tradeoffSpell(entity) + spellMight(entity, element);
  const surge = powerKind(entity, 'surge');
  if (
    surge &&
    entity.maxMagicka > 0 &&
    Number.isFinite(entity.magicka) &&
    entity.magicka > (entity.maxMagicka * surge.above) / 100
  )
    pct += surge.pct;
  return Math.min(SPELL_POWER_MOST, pct);
}
/** BAL9c: Magnus's Gaze - the points MY damage spell takes off a foe's saving throw (spellcast.js savingChance, after the
 *  immunity). */
export const lootSpellPierce = (entity, target) =>
  mine(entity) && target && !target.isPlayer ? (powerKind(entity, 'pierce')?.points ?? 0) : 0;

/** CAST-SPEED: MY casting hands' speed - the castSpeed lines I wear, summed under the cap, a percent onto the cast's rate
 *  (systems/castSpeed.js castRate). */
export function lootCastSpeed(entity) {
  if (!mine(entity)) return 0;
  return Math.min(CAST_SPEED_CAP, wornSum(entity, 'castSpeed'));
}

// ── LOOT5: the absorption roll, the round, the find ─────────────────
/** Hagraven's Pact: the chance (%) a Destruction spell that strikes me is absorbed (absorption.js's own roll, under DFU's
 *  two gates). */
export const lootAbsorbChance = (target) => (here(target) ? (powerKind(target, 'absorb')?.chance ?? 0) : 0);
const READY = Object.freeze({
  vigil: { at: () => _s.vigilReady, line: "The Ghost-King's Vigil is ready again.", kind: 'vigil' },
  grace: { at: () => _s.graceReady, line: 'Divine Grace is ready again.', kind: 'grace' },
  haste: { at: () => _s.hasteReady, line: null, kind: 'haste' }, // ten seconds: no word worth saying
  [MENDING_KIND]: { at: () => _s.mendingReady, line: null, kind: MENDING_KIND }, // half a minute, mid-fight: no word either
});
/** THE MAGIC ROUND: Hist-Sap's regeneration, Titan's Mending's heal, (BAL9c) the Wellspring of Artaeum's magicka, and
 *  "ready again" for a recovery that ran out with its power still worn. */
export function lootRound(entity) {
  if (!here(entity)) return;
  if (_s.mendingRounds > 0) mendingRound(entity);
  const hist = powerKind(entity, 'regen');
  if (hist && entity.maxHealth > 0 && entity.health > 0 && entity.health < entity.maxHealth) {
    {
      const held = regenShare((entity.maxHealth * (share(entity) < 0.5 ? hist.low : hist.pct)) / 100, 'hist', entity);
      if (held > 0) healMine(entity, held);
    } // AUDIT WORLD-EVENTS L1-3: a natural regeneration - held in a made level (systems/courtRules.js)
  }
  // BAL9c: the Wellspring of Artaeum - a share of my magicka, more under half; never for a career that cannot regenerate
  // it (NoRegenSpellPoints), where rest's own gate holds it back (offline - REST-MANA1: online every career's comes back)
  const well = powerKind(entity, 'attune');
  if (
    well &&
    entity.maxMagicka > 0 &&
    entity.health > 0 &&
    Number.isFinite(entity.magicka) &&
    entity.magicka < entity.maxMagicka &&
    !(hasSpecialAbility(entity.career, SPECIAL_ABILITY.NoRegenSpellPoints) && !restIgnoresNoRegen())
  ) {
    gainMana(entity, (entity.maxMagicka * (entity.magicka < entity.maxMagicka / 2 ? well.low : well.pct)) / 100);
  }
  if (!_s.recovering.size) return;
  const now = _now();
  for (const k of [..._s.recovering]) {
    const r = READY[k];
    if (now < r.at() || lootSpireHeld(k)) continue; // EG-ZH: a death save the Spire holds is said at its Redoubt
    _s.recovering.delete(k);
    if (r.line && powerKind(entity, r.kind)) say(r.line);
  }
}
/** Fortune's Favour: the host door's finder (lootRarity.js registerLegendaryFind) - the Legendary threshold times the
 *  power's own, while MY entity wears it. */
export function lootFind() {
  const me = playerDoor()?.player?.() ?? playerEntity;
  return powerKind(me, 'fortune')?.mult ?? 1;
}

// ── LOOT15: the wardrobe's powers, folded ─────────────────────────
/** LOOT15 (the Loot arc II, bible/06-Systems/Loot-II-Arc.md section 7): THE ROAD'S AND THE COURT'S POWERS are FOLDED onto
 *  MY entity (systems/entityMods.js), so the leaves that read them stay import-free - survival's felt temperature (the
 *  degrees, survival/needs.js through wardrobeCtx), DRESS1's standing (clothingStanding.js), the shared fatigue and fall
 *  laws (scenes/shared.js), skillValue. A power counts once (wornPowers); nothing for anyone but me, with the switch off,
 *  or in a duel. Unseen answers the hood of the piece that carries it - the hood up, 25 Stealth; down, none. */
export function wardrobeFold(entity) {
  const powers = wornPowers(entity);
  let mods = null;
  const m = () => (mods ??= newMods());
  foldTradeoffs(entity, m); // the trade-offs' standing changes, and the health a broken Blood Oath takes
  const oathLess = oathHealthLess(entity);
  if (oathLess > 0) m().healthLess += oathLess;
  for (const { power: p, item } of powers) {
    switch (p.kind) {
      case 'climate':
        m().heatDegrees += p.heat ?? 0;
        m().coldDegrees += p.cold ?? 0;
        break;
      case 'longroad':
        m().fatigueLess += p.fatigue ?? 0;
        m().fallLess += p.fall ?? 0;
        break;
      case 'bearing': {
        const s = m().standing;
        for (let g = 0; g < s.length; g++) s[g] += p.standing ?? 0;
        break;
      }
      case 'hood':
        if (hoodUp(item)) m().skills[p.skill] = (m().skills[p.skill] ?? 0) + (p.more ?? 0);
        break;
      default:
        break;
    }
  }
  return mods ?? EMPTY_MODS;
}

// ── registered at import ───────────────────────────────────────────
export const LOOT_POWERS = 'lootPowers';
registerWeaponBlowMod(LOOT_POWERS, lootBlow);
registerWholeBlowMod(LOOT_POWERS, lootWholeBlow);
registerPlayerStrikeListener(LOOT_POWERS, lootStrike);
registerAttackResolutionListener(LOOT_POWERS, ({ shieldBlocked, target }) => shieldBlocked && lootBlocked(target));
registerPlayerBlowLanded(LOOT_POWERS, lootLanded);
registerSpellCostMod(LOOT_POWERS, lootCastCost);
registerCastSpeedMod(LOOT_POWERS, lootCastSpeed); // CAST-SPEED
registerSpellPowerMod(LOOT_POWERS, lootSpellPower); // BAL9c
registerSpellPierceMod(LOOT_POWERS, lootSpellPierce); // BAL9c
registerSpellSwing(LOOT_POWERS, (caster) => gamble(caster, _rand)); // the Gambler's roll of a spell's hit
registerPlayerDamageMod(LOOT_POWERS, lootDamageMod); // LOOT5
registerPlayerDeathSave(LOOT_POWERS, lootDeathSave);
registerPlayerHurtListener(LOOT_POWERS, lootHurt);
registerPlayerDoorOpen(LOOT_POWERS, lootDoorOpen);
registerPlayerKillListener(LOOT_POWERS, lootKill);
registerAbsorptionChance(LOOT_POWERS, lootAbsorbChance);
registerMagicRoundHook(LOOT_POWERS, lootRound);
registerLegendaryFind(LOOT_POWERS, lootFind);
registerRollerLevel(() => {
  const me = playerDoor()?.player?.();
  return me ? lootGateLevel(me) : null;
}); // LOOT-GATE: the live player's level holds the top tiers back - none before a host publish; MENTOR2: the real one while mentoringes its door, so a bare roll (a test, a tool) rolls at its source alone
registerEntityFold(LOOT_POWERS, wardrobeFold, { gear: true }); // LOOT15
registerSpireRedoubt(LOOT_POWERS, lootRedoubtTaken); // EG-ZH: Divine Grace and the Vigil recover at a Redoubt in a breach

/** LOOT5: THE HUD'S CHIPS for the powers now, beside the sets' (scenes/world.js hands both to the HUD) - each
 *  `{ key, set: 'legendary', name, text, state }`: Flow's and Bedrock's stacks and seconds, Dawnward's charges, a
 *  recovery running, the trade-offs' own (tradeoffPowers.js), a ward's (supportGuards.js) and the special gems' (specialGems/gemChips.js). [] for anyone but me, and while the powers sleep. */
export function lootHudChips(entity, now = _now()) {
  const own = [...counterChips(entity), ...tradeoffChips(entity), ...supportChips(entity), ...gemHudChips(entity)];
  return [...powersHudChips(entity, now), ...own];
}
/** Shield Counter's chip, from a block until the next hit. */
function counterChips(entity) {
  const more = counterNow(entity);
  if (!(more > 0)) return [];
  const name = t('loot.name.shieldCounter', 'Shield Counter');
  return [{ key: 'shieldCounter', set: 'legendary', name, text: `+${more}%`, state: 'active' }];
}
function powersHudChips(entity, now) {
  const powers = wornPowers(entity);
  if (!powers.length) return [];
  const has = (k) => powers.some((p) => p.power.kind === k);
  const left = (t) => Math.max(0, Math.ceil(t - now));
  const time = (n) => (n >= 60 ? `${Math.floor(n / 60)}:${String(n % 60).padStart(2, '0')}` : `${n}s`);
  // EG-ZH: a death save the Spire holds reads "Redoubt", however its timer stands (Elite-Gates.md section 15)
  const wait = (k, field) => (lootSpireHeld(k) ? 'Redoubt' : left(_s[field]) ? time(left(_s[field])) : '');
  const out = [];
  if (has('flow') && flowStacks(now))
    out.push({
      key: 'flow',
      set: 'legendary',
      name: `Flow ${flowStacks(now)}`,
      text: time(left(_blows.flowUntil)),
      state: 'active',
    });
  if (has('bedrock') && bedrockStacks(now))
    out.push({
      key: 'bedrock',
      set: 'legendary',
      name: `Bedrock ${bedrockStacks(now)}`,
      text: time(left(_s.bedrockUntil)),
      state: 'active',
    });
  if (has('dawnward') && _s.charges)
    out.push({
      key: 'dawnward',
      set: 'legendary',
      name: 'Dawnward',
      text: `${_s.charges}/${powerKind(entity, 'dawnward').charges}`,
      state: 'active',
    });
  if (has('vigil') && wait('vigil', 'vigilReady'))
    out.push({ key: 'vigil', set: 'legendary', name: 'Vigil', text: wait('vigil', 'vigilReady'), state: 'recovering' });
  if (has('grace') && wait('grace', 'graceReady'))
    out.push({
      key: 'grace',
      set: 'legendary',
      name: 'Divine Grace',
      text: wait('grace', 'graceReady'),
      state: 'recovering',
    });
  if (has('haste') && left(_s.hasteReady))
    out.push({ key: 'haste', set: 'legendary', name: 'Haste', text: time(left(_s.hasteReady)), state: 'recovering' });
  if (has(MENDING_KIND) && left(_s.mendingReady))
    out.push({
      key: MENDING_KIND,
      set: 'legendary',
      name: 'Mending',
      text: time(left(_s.mendingReady)),
      state: 'recovering',
    });
  return out;
}

/** Tests only: every carry and power fresh, a clock and a chance of their own (seconds, [0, 1)). */
export function _resetLootPowersForTests() {
  _carry = new WeakMap();
  _resetPlayerHealForTests();
  _s = freshState();
  _hexed = new WeakMap();
  _blows = freshBlows();
  _say = (line) => {
    hudText(line);
  };
}
export function _setLootPowersClockForTests(fn) {
  _now = typeof fn === 'function' ? fn : () => performance.now() / 1000;
}
export function _setLootPowersRandForTests(fn) {
  _rand = typeof fn === 'function' ? fn : Math.random;
}
