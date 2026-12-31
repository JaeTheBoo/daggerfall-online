// @ts-check
// The name and the sentence of each special gem effect. The sentence reads its numbers off the effects' own table, so
// the card and the effect never differ.
import { t } from '../textManager.js';
import { GEM_EFFECTS } from './effectNumbers.js';

/** Each effect's name, in the player's language. @type {Readonly<Record<string, () => string>>} */
const NAMES = Object.freeze({
  frostbite: () => t('gem.effect.frostbite', 'Frostbite'),
  dazzle: () => t('gem.effect.dazzle', 'Dazzle'),
  graspingVines: () => t('gem.effect.graspingVines', 'Grasping Vines'),
  stormArc: () => t('gem.effect.stormArc', 'Storm Arc'),
  skystone: () => t('gem.effect.skystone', 'Skystone'),
  carryThrough: () => t('gem.effect.carryThrough', 'Carry Through'),
  firebrand: () => t('gem.effect.firebrand', 'Firebrand'),
  frostbrand: () => t('gem.effect.frostbrand', 'Frostbrand'),
  stormbrand: () => t('gem.effect.stormbrand', 'Stormbrand'),
  venombrand: () => t('gem.effect.venombrand', 'Venombrand'),
  spellbrand: () => t('gem.effect.spellbrand', 'Spellbrand'),
  emberBurst: () => t('gem.effect.emberBurst', 'Ember Burst'),
  seekingWisps: () => t('gem.effect.seekingWisps', 'Seeking Wisps'),
  phantomBlades: () => t('gem.effect.phantomBlades', 'Phantom Blades'),
  mindOfFire: () => t('gem.effect.mindOfFire', 'Mind of Fire'),
  mindOfFrost: () => t('gem.effect.mindOfFrost', 'Mind of Frost'),
  mindOfStorms: () => t('gem.effect.mindOfStorms', 'Mind of Storms'),
  mindOfVenom: () => t('gem.effect.mindOfVenom', 'Mind of Venom'),
  mindOfMagic: () => t('gem.effect.mindOfMagic', 'Mind of Magic'),
  risingTempo: () => t('gem.effect.risingTempo', 'Rising Tempo'),
  hailstorm: () => t('gem.effect.hailstorm', 'Hailstorm'),
  maelstrom: () => t('gem.effect.maelstrom', 'Maelstrom'),
  aftershock: () => t('gem.effect.aftershock', 'Aftershock'),
  dustVeil: () => t('gem.effect.dustVeil', 'Dust Veil'),
  luckyBreak: () => t('gem.effect.luckyBreak', 'Lucky Break'),
  staticCharge: () => t('gem.effect.staticCharge', 'Static Charge'),
  ringingShield: () => t('gem.effect.ringingShield', 'Ringing Shield'),
  frostNova: () => t('gem.effect.frostNova', 'Frost Nova'),
  breakwater: () => t('gem.effect.breakwater', 'Breakwater'),
  clearBlood: () => t('gem.effect.clearBlood', 'Clear Blood'),
  skyStep: () => t('gem.effect.skyStep', 'Sky Step'),
  shatterward: () => t('gem.effect.shatterward', 'Shatterward'),
  fireTrail: () => t('gem.effect.fireTrail', 'Fire Trail'),
  afterimage: () => t('gem.effect.afterimage', 'Afterimage'),
  circlingStones: () => t('gem.effect.circlingStones', 'Circling Stones'),
  slippedMoment: () => t('gem.effect.slippedMoment', 'Slipped Moment'),
  arcaneSkin: () => t('gem.effect.arcaneSkin', 'Arcane Skin'),
  decoy: () => t('gem.effect.decoy', 'Decoy'),
  reflect: () => t('gem.effect.reflect', 'Reflect'),
  giantForm: () => t('gem.effect.giantForm', 'Giant Form'),
  soulLantern: () => t('gem.effect.soulLantern', 'Soul Lantern'),
  sharedDraught: () => t('gem.effect.sharedDraught', 'Shared Draught'),
  wayfinder: () => t('gem.effect.wayfinder', 'Wayfinder'),
  bodyguard: () => t('gem.effect.bodyguard', 'Bodyguard'),
  lastReserve: () => t('gem.effect.lastReserve', 'Last Reserve'),
  coinDraw: () => t('gem.effect.coinDraw', 'Coin Draw'),
  overflow: () => t('gem.effect.overflow', 'Overflow'),
  twinArts: () => t('gem.effect.twinArts', 'Twin Arts'),
  healingLight: () => t('gem.effect.healingLight', 'Healing Light'),
  splitBolt: () => t('gem.effect.splitBolt', 'Split Bolt'),
  lingeringGround: () => t('gem.effect.lingeringGround', 'Lingering Ground'),
  pounce: () => t('gem.effect.pounce', 'Pounce'),
  guardianFlame: () => t('gem.effect.guardianFlame', 'Guardian Flame'),
  contagion: () => t('gem.effect.contagion', 'Contagion'),
  constellation: () => t('gem.effect.constellation', 'Constellation'),
  twoMoons: () => t('gem.effect.twoMoons', 'Two Moons'),
  sharedFate: () => t('gem.effect.sharedFate', 'Shared Fate'),
  restlessDead: () => t('gem.effect.restlessDead', 'Restless Dead'),
});

/** What each effect does. @type {Readonly<Record<string, (numbers: Record<string, number>) => string>>} */
const DOES = Object.freeze({
  frostbite: (numbers) =>
    t(
      'gem.does.frostbite',
      'Each hit slows the enemy for {seconds} seconds: its movement by {slow}% and its attacks by {attackSlow}%.',
      numbers,
    ),
  dazzle: () => t('gem.does.dazzle', 'Your first hit on each enemy makes its next attack miss.'),
  graspingVines: (numbers) =>
    t(
      'gem.does.graspingVines',
      '{chance}% chance on a hit to root the enemy for {seconds} seconds. It can still attack.',
      numbers,
    ),
  stormArc: (numbers) =>
    t(
      'gem.does.stormArc',
      '{chance}% chance on a hit to arc to {enemies} enemies within {range} meters, for {share}% of the hit as shock.',
      numbers,
    ),
  skystone: (numbers) =>
    t(
      'gem.does.skystone',
      '{chance}% chance on a hit to drop a burning rock a second later. It does {share}% of the hit as fire within {radius} meters.',
      numbers,
    ),
  carryThrough: (numbers) =>
    t(
      'gem.does.carryThrough',
      'Damage beyond what killed an enemy passes to the nearest one within {range} meters, up to {most}% of the hit.',
      numbers,
    ),
  firebrand: (numbers) =>
    t('gem.does.firebrand', '{share}% of the weapon’s damage becomes fire. Armor does not stop that part.', numbers),
  frostbrand: (numbers) =>
    t('gem.does.frostbrand', '{share}% of the weapon’s damage becomes frost. Armor does not stop that part.', numbers),
  stormbrand: (numbers) =>
    t('gem.does.stormbrand', '{share}% of the weapon’s damage becomes shock. Armor does not stop that part.', numbers),
  venombrand: (numbers) =>
    t('gem.does.venombrand', '{share}% of the weapon’s damage becomes poison. Armor does not stop that part.', numbers),
  spellbrand: (numbers) =>
    t('gem.does.spellbrand', '{share}% of the weapon’s damage becomes magic. Armor does not stop that part.', numbers),
  emberBurst: (numbers) =>
    t(
      'gem.does.emberBurst',
      'An enemy you kill explodes, for {share}% of the killing hit as fire to the nearest {enemies} enemies within {radius} meters.',
      numbers,
    ),
  seekingWisps: (numbers) =>
    t(
      'gem.does.seekingWisps',
      '{chance}% chance on a hit to release {wisps} wisps. They home in on enemies within {range} meters, for {share}% of the hit each as magic.',
      numbers,
    ),
  phantomBlades: (numbers) =>
    t(
      'gem.does.phantomBlades',
      '{chance}% chance on a hit to pierce the enemy with {blades} phantom blades. Each does {share}% of the hit, and the bleed {bleed}% over {bleedSeconds} seconds.',
      numbers,
    ),
  mindOfFire: (numbers) =>
    t(
      'gem.does.mindOfFire',
      'Each hit does extra fire damage: {share}% of the hit for every {per} Intelligence.',
      numbers,
    ),
  mindOfFrost: (numbers) =>
    t(
      'gem.does.mindOfFrost',
      'Each hit does extra frost damage: {share}% of the hit for every {per} Intelligence.',
      numbers,
    ),
  mindOfStorms: (numbers) =>
    t(
      'gem.does.mindOfStorms',
      'Each hit does extra shock damage: {share}% of the hit for every {per} Intelligence.',
      numbers,
    ),
  mindOfVenom: (numbers) =>
    t(
      'gem.does.mindOfVenom',
      'Each hit does extra poison damage: {share}% of the hit for every {per} Intelligence.',
      numbers,
    ),
  mindOfMagic: (numbers) =>
    t(
      'gem.does.mindOfMagic',
      'Each hit does extra magic damage: {share}% of the hit for every {per} Intelligence.',
      numbers,
    ),
  risingTempo: (numbers) =>
    t(
      'gem.does.risingTempo',
      'Each hit in a row gives {speed}% attack speed for {seconds} seconds, up to {most}%. A miss ends it.',
      numbers,
    ),
  hailstorm: (numbers) =>
    t(
      'gem.does.hailstorm',
      '{chance}% chance on a hit to start a {seconds}-second hailstorm within {radius} meters. It does {share}% of the hit as frost each second.',
      numbers,
    ),
  maelstrom: (numbers) =>
    t(
      'gem.does.maelstrom',
      '{chance}% chance on a hit to pull enemies within {radius} meters to your target, once in {cooldown} seconds.',
      numbers,
    ),
  aftershock: (numbers) =>
    t(
      'gem.does.aftershock',
      'Landing from a jump staggers enemies within {radius} meters, once in {cooldown} seconds.',
      numbers,
    ),
  dustVeil: (numbers) =>
    t(
      'gem.does.dustVeil',
      '{chance}% chance when you are hit to raise sand for {seconds} seconds. Enemies within {radius} meters miss {miss}% more often.',
      numbers,
    ),
  luckyBreak: (numbers) =>
    t('gem.does.luckyBreak', 'When an enemy misses you, you get back {share}% of your fatigue.', numbers),
  staticCharge: (numbers) =>
    t(
      'gem.does.staticCharge',
      'Each blow you take adds a charge. Charge {blows} sets off a shock wave, for {share}% of your average hit to the nearest {enemies} enemies within {radius} meters.',
      numbers,
    ),
  ringingShield: (numbers) =>
    t(
      'gem.does.ringingShield',
      'A blow you block staggers enemies within {radius} meters, once in {cooldown} seconds.',
      numbers,
    ),
  frostNova: (numbers) =>
    t(
      'gem.does.frostNova',
      'Dropping below {below}% health freezes enemies within {radius} meters for {seconds} seconds, once in {cooldown} seconds.',
      numbers,
    ),
  breakwater: (numbers) =>
    t(
      'gem.does.breakwater',
      'When {enemies} or more enemies are within {radius} meters, a wave pushes them back {push} meters, once in {cooldown} seconds.',
      numbers,
    ),
  clearBlood: (numbers) =>
    t(
      'gem.does.clearBlood',
      'Poison or paralysis on you ends after {after} seconds, once in {cooldown} seconds.',
      numbers,
    ),
  skyStep: () => t('gem.does.skyStep', 'You can jump once more in mid-air.'),
  shatterward: (numbers) =>
    t(
      'gem.does.shatterward',
      'A magic shield on you that breaks bursts, for {share}% of your average hit as magic within {radius} meters, once in {cooldown} seconds.',
      numbers,
    ),
  fireTrail: (numbers) =>
    t(
      'gem.does.fireTrail',
      'Running leaves flames for {seconds} seconds. They do {share}% of your average hit as fire each second.',
      numbers,
    ),
  afterimage: (numbers) =>
    t(
      'gem.does.afterimage',
      'When you dodge a blow, that enemy attacks a copy of you for {seconds} seconds, once in {cooldown} seconds.',
      numbers,
    ),
  circlingStones: (numbers) =>
    t(
      'gem.does.circlingStones',
      'A stone rises every {every} seconds, up to {most}. It makes a blow {lighter}% lighter, then hits the attacker for {share}% of your average hit.',
      numbers,
    ),
  slippedMoment: (numbers) =>
    t(
      'gem.does.slippedMoment',
      'A perfect dodge slows enemies within {radius} meters by {slow}% for {seconds} seconds, once in {cooldown} seconds.',
      numbers,
    ),
  arcaneSkin: (numbers) =>
    t(
      'gem.does.arcaneSkin',
      'Magicka pays for {share}% of each hit you take, at {magicka} magicka a point, while you have any.',
      numbers,
    ),
  decoy: (numbers) =>
    t(
      'gem.does.decoy',
      'Below {below}% health, a copy of you draws attacks for {seconds} seconds, once in {cooldown} seconds.',
      numbers,
    ),
  reflect: (numbers) =>
    t(
      'gem.does.reflect',
      '{chance}% chance to send an enemy’s spell back at its caster at full power. You take none of it.',
      numbers,
    ),
  giantForm: (numbers) =>
    t(
      'gem.does.giantForm',
      'After you lose your full health in damage, you grow for {seconds} seconds, once in {cooldown}: {damage}% more damage, {reach} meter more reach, no stagger.',
      numbers,
    ),
  soulLantern: (numbers) =>
    t('gem.does.soulLantern', 'A kill leaves an orb that heals you or an ally for {share}% of max health.', numbers),
  sharedDraught: (numbers) =>
    t(
      'gem.does.sharedDraught',
      'When you drink a healing potion, allies within {radius} meters get {share}% of the healing.',
      numbers,
    ),
  wayfinder: (numbers) =>
    t('gem.does.wayfinder', 'After {after} seconds without fighting, you run {speed}% faster.', numbers),
  bodyguard: (numbers) =>
    t(
      'gem.does.bodyguard',
      'Your sworn Revenant within {range} meters takes a blow meant for you, once in {cooldown} seconds.',
      numbers,
    ),
  lastReserve: (numbers) =>
    t(
      'gem.does.lastReserve',
      'Below {below}% magicka, you get {share}% of it back, once in {cooldown} seconds.',
      numbers,
    ),
  coinDraw: (numbers) =>
    t('gem.does.coinDraw', 'Gold from enemies you kill within {range} meters comes to you.', numbers),
  overflow: (numbers) =>
    t('gem.does.overflow', 'Healing past full becomes a shield, up to {most}% of max health.', numbers),
  twinArts: (numbers) =>
    t(
      'gem.does.twinArts',
      'After a damage spell, your next weapon hit does {share}% more as magic. After a weapon hit, your next damage spell costs {cost}% less.',
      numbers,
    ),
  healingLight: (numbers) =>
    t(
      'gem.does.healingLight',
      'Your healing spell leaves a circle of light for {seconds} seconds. It heals allies in it for {share}% of the spell.',
      numbers,
    ),
  splitBolt: (numbers) =>
    t(
      'gem.does.splitBolt',
      'A damage spell that hits one enemy also hits {enemies} others within {range} meters, for {share}% each.',
      numbers,
    ),
  lingeringGround: (numbers) =>
    t(
      'gem.does.lingeringGround',
      'Your area damage spells stay on the ground for {seconds} seconds, for {share}% of the spell each second.',
      numbers,
    ),
  pounce: (numbers) =>
    t(
      'gem.does.pounce',
      'After {after} seconds without attacking, your next hit or damage spell does {share}% more.',
      numbers,
    ),
  guardianFlame: (numbers) =>
    t(
      'gem.does.guardianFlame',
      'A flame burns an enemy within {radius} meters every {every} seconds, for {share}% of your average hit.',
      numbers,
    ),
  contagion: (numbers) =>
    t(
      'gem.does.contagion',
      'When an enemy dies, your poison, burns, bleeds and lasting spells on it jump to the nearest enemy within {range} meters.',
      numbers,
    ),
  constellation: (numbers) =>
    t(
      'gem.does.constellation',
      'Each kill lights a star above you. Star {stars} drops them all on enemies near you, for {share}% of your average hit each.',
      numbers,
    ),
  twoMoons: (numbers) =>
    t(
      'gem.does.twoMoons',
      'The full moon gives {share}% spell damage and the new moon {share}% weapon damage. In between, you get a part of each.',
      numbers,
    ),
  sharedFate: (numbers) =>
    t(
      'gem.does.sharedFate',
      'Your hit links up to {enemies} enemies near the target for {seconds} seconds. Each takes {share}% of the damage the others take.',
      numbers,
    ),
  restlessDead: (numbers) =>
    t(
      'gem.does.restlessDead',
      '{chance}% chance that an enemy you kill rises as a ghost and fights for you for {seconds} seconds.',
      numbers,
    ),
});

/** An effect's name, or '' for none of ours. @param {string} effect */
export const gemEffectName = (effect) => NAMES[effect]?.() ?? '';

/** What an effect does, or '' for none of ours. @param {string} effect */
export const effectSentence = (effect) =>
  DOES[effect]?.(
    /** @type {Record<string, number>} */ (GEM_EFFECTS[/** @type {keyof typeof GEM_EFFECTS} */ (effect)]),
  ) ?? '';
