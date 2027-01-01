// @ts-check
// The numbers of the fifty-eight special gem effects, one home for the effects themselves and for the words on a gem's
// card. A `chance`, a `share`, a speed and any part of something is in per cent, a time in seconds, a distance in metres.
// `share` is of the hit that set the effect off, or of the player's average hit where no hit did. Pure, and a leaf.

/** What each Brand does: the part of a hit that becomes its element. */
const BRAND = Object.freeze({ share: 50 });
/** What each Mind does: this much of the hit for every `per` points of Intelligence. */
const MIND = Object.freeze({ share: 1, per: 10 });

/** Every effect's numbers, by its key (net/specialGemLaw.js). */
export const GEM_EFFECTS = Object.freeze({
  // on a weapon
  frostbite: Object.freeze({ slow: 20, attackSlow: 10, seconds: 3 }),
  dazzle: Object.freeze({}),
  graspingVines: Object.freeze({ chance: 10, seconds: 2 }),
  stormArc: Object.freeze({ chance: 20, enemies: 3, range: 6, share: 40 }),
  skystone: Object.freeze({ chance: 10, delay: 1, share: 60, radius: 2 }),
  carryThrough: Object.freeze({ range: 5, most: 50 }),
  firebrand: BRAND,
  frostbrand: BRAND,
  stormbrand: BRAND,
  venombrand: BRAND,
  spellbrand: BRAND,
  emberBurst: Object.freeze({ share: 40, enemies: 5, radius: 4 }),
  seekingWisps: Object.freeze({ chance: 15, wisps: 3, range: 10, share: 20, float: 1, life: 5, most: 6 }),
  phantomBlades: Object.freeze({ chance: 10, blades: 6, share: 10, delay: 0.5, bleed: 30, bleedSeconds: 3 }),
  mindOfFire: MIND,
  mindOfFrost: MIND,
  mindOfStorms: MIND,
  mindOfVenom: MIND,
  mindOfMagic: MIND,
  risingTempo: Object.freeze({ speed: 4, seconds: 4, most: 20 }),
  hailstorm: Object.freeze({ chance: 10, seconds: 5, radius: 3, share: 25 }),
  maelstrom: Object.freeze({ chance: 10, radius: 6, cooldown: 10 }),
  // on armour
  aftershock: Object.freeze({ radius: 3, cooldown: 15 }),
  dustVeil: Object.freeze({ chance: 10, seconds: 3, radius: 3, miss: 20 }),
  luckyBreak: Object.freeze({ share: 3 }),
  staticCharge: Object.freeze({ blows: 5, share: 60, enemies: 5, radius: 4 }),
  ringingShield: Object.freeze({ radius: 3, cooldown: 8 }),
  frostNova: Object.freeze({ below: 50, radius: 5, seconds: 2, cooldown: 30 }),
  breakwater: Object.freeze({ enemies: 3, radius: 3, push: 4, cooldown: 20 }),
  clearBlood: Object.freeze({ after: 2, cooldown: 60 }),
  skyStep: Object.freeze({}),
  shatterward: Object.freeze({ share: 80, radius: 4, cooldown: 8 }),
  fireTrail: Object.freeze({ seconds: 3, share: 10 }),
  afterimage: Object.freeze({ seconds: 4, bossSeconds: 2, cooldown: 20 }),
  circlingStones: Object.freeze({ every: 8, most: 3, lighter: 30, share: 20 }),
  slippedMoment: Object.freeze({ radius: 8, slow: 50, seconds: 2, cooldown: 15 }),
  arcaneSkin: Object.freeze({ share: 25, magicka: 2 }),
  decoy: Object.freeze({ below: 30, seconds: 5, cooldown: 60 }),
  reflect: Object.freeze({ chance: 20 }),
  giantForm: Object.freeze({ seconds: 8, damage: 40, reach: 1, height: 50, cooldown: 90 }),
  // on an accessory
  soulLantern: Object.freeze({ share: 3 }),
  sharedDraught: Object.freeze({ radius: 8, share: 30 }),
  wayfinder: Object.freeze({ after: 5, speed: 10 }),
  bodyguard: Object.freeze({ range: 10, cooldown: 30 }),
  lastReserve: Object.freeze({ below: 20, share: 30, cooldown: 45 }),
  coinDraw: Object.freeze({ range: 15 }),
  overflow: Object.freeze({ most: 10 }),
  twinArts: Object.freeze({ share: 20, cost: 10, seconds: 5 }),
  healingLight: Object.freeze({ seconds: 4, share: 20, radius: 3 }),
  splitBolt: Object.freeze({ enemies: 2, range: 8, share: 10 }),
  lingeringGround: Object.freeze({ seconds: 4, share: 5 }),
  pounce: Object.freeze({ after: 3, share: 40 }),
  guardianFlame: Object.freeze({ radius: 3, every: 2, share: 15 }),
  contagion: Object.freeze({ range: 6 }),
  constellation: Object.freeze({ stars: 5, share: 60, seconds: 30, range: 10 }),
  twoMoons: Object.freeze({ share: 12 }),
  sharedFate: Object.freeze({ enemies: 3, range: 6, seconds: 5, share: 15 }),
  restlessDead: Object.freeze({ chance: 10, seconds: 8 }),
});
/** @typedef {keyof typeof GEM_EFFECTS} GemEffect */

/** How much more a technique does from a gem than its own table says, in per cent. */
export const GEM_TECHNIQUE_POWER = 15;
