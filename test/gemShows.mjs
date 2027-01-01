// The shows of the special gems' effects and techniques as the fights hand them out (src/systems/specialGems/), for the
// tests of their looks and sounds: each one's moments, as [seconds, name, show], on three enemies.

/** @typedef {[number, string, any]} Moment */

/** An enemy as a scene keeps it. @param {number} x @param {number} z */
export const foeAt = (x, z) => ({
  ai: { feet: [x, 0, z] },
  batch: { size: { h: 1.9 } },
  mobileType: 7,
  mobile: { gender: 'male' },
  entity: {},
});

/** Every show, by the effect's or the technique's name.
 *  @type {Readonly<Record<string, (foes: any[]) => Moment[]>>} */
export const GEM_SHOWS = Object.freeze({
  frostbite: ([foe]) => [[0, 'frostbite', { foe, seconds: 3 }]],
  dazzle: ([foe]) => [[0, 'dazzle', { foe }]],
  graspingVines: ([foe]) => [[0, 'graspingVines', { foe, seconds: 2 }]],
  stormArc: ([foe, ...foes]) => [[0, 'stormArc', { foe, foes }]],
  skystone: ([foe]) => [[0, 'skystone', { foe, seconds: 1 }]],
  ...Object.fromEntries(
    ['fire', 'frost', 'storm', 'venom', 'spell'].map((kind) => [
      `${kind}brand`,
      ([foe]) => [[0, `${kind}brand`, { foe }]],
    ]),
  ),
  ...Object.fromEntries(
    ['Fire', 'Frost', 'Storms', 'Venom', 'Magic'].map((kind) => [
      `mindOf${kind}`,
      ([foe]) => [[0, `mindOf${kind}`, { foe }]],
    ]),
  ),
  emberBurst: ([foe]) => [[0, 'emberBurst', { at: foe.ai.feet }]],
  seekingWisps: ([foe, second, third]) => [
    [0, 'seekingWisps', { foe, count: 3 }],
    ...[second, third, second].map((prey, index) => [
      1 + index / 10,
      'seekingWisps',
      { at: foe.ai.feet, foe: prey, seconds: 0.4 },
    ]),
  ],
  phantomBlades: ([foe]) => [[0, 'phantomBlades', { foe, count: 6, seconds: 0.5 }]],
  hailstorm: ([foe]) => [[0, 'hailstorm', { at: foe.ai.feet, seconds: 5 }]],
  maelstrom: ([foe, ...foes]) => [[0, 'maelstrom', { foe, foes }]],
  pounce: ([foe]) => [[0, 'pounce', { foe }]],
  sharedFate: ([foe, ...foes]) => [
    [0, 'sharedFate', { foe, foes, seconds: 5 }],
    [2, 'sharedFate', { foe }],
  ],
  contagion: ([foe, second]) => [[0, 'contagion', { at: foe.ai.feet, foe: second }]],
  aftershock: (foes) => [[0, 'aftershock', { foes }]],
  dustVeil: () => [[0, 'dustVeil', { seconds: 3 }]],
  frostNova: (foes) => [[0, 'frostNova', { foes, seconds: 2 }]],
  breakwater: (foes) => [[0, 'breakwater', { foes }]],
  reflect: ([foe]) => [[0, 'reflect', { foe, element: 'frost' }]],
  staticCharge: (foes) => [
    ...[1, 2, 3, 4].map((count) => [count * 0.4 - 0.4, 'staticCharge', { count }]),
    [2, 'staticCharge', { count: 5, foes }],
  ],
  ringingShield: (foes) => [[0, 'ringingShield', { foes }]],
  shatterward: (foes) => [[0, 'shatterward', { foes }]],
  overflow: () => [
    [0, 'overflow', { count: 20 }],
    [2.5, 'overflow', { count: 9 }],
    [3, 'overflow', { count: 0 }],
  ],
  circlingStones: ([foe]) => [
    ...[1, 2, 3].map((count) => [count * 0.6 - 0.6, 'circlingStones', { count }]),
    [2.4, 'circlingStones', { foe, count: 2 }],
  ],
  slippedMoment: (foes) => [[0, 'slippedMoment', { foes, seconds: 2 }]],
  arcaneSkin: () => [[0, 'arcaneSkin', {}]],
  skyStep: () => [[0, 'skyStep', { at: [0, 1, 0] }]],
  fireTrail: () => [0, 1, 2, 3].map((step) => [step * 0.3, 'fireTrail', { at: [step - 1.5, 0, 1.5], seconds: 3 }]),
  afterimage: ([foe]) => [[0, 'afterimage', { at: [-0.8, 0, 0.6], foe, seconds: 4 }]],
  decoy: (foes) => [[0, 'decoy', { at: [-0.8, 0, 0.6], foes, seconds: 5 }]],
  giantForm: () => [[0, 'giantForm', { seconds: 8 }]],
  bodyguard: () => [[0, 'bodyguard', { at: [2, 0, 1] }]],
  soulLantern: () => [
    [0, 'soulLantern', { at: [0.8, 0, 1.2], seconds: 15 }],
    [2, 'soulLantern', { at: [0.8, 0, 1.2], seconds: 0 }],
  ],
  guardianFlame: ([foe]) => [
    [0, 'guardianFlame', {}],
    [2, 'guardianFlame', { foe }],
  ],
  lastReserve: () => [[0, 'lastReserve', {}]],
  coinDraw: () => [[0, 'coinDraw', { at: [0.8, 0, 3], count: 60 }]],
  sharedDraught: () => [[0, 'sharedDraught', { foes: [{ feet: [1.6, 0, 1.5] }, { feet: [-1.6, 0, 2] }] }]],
  healingLight: () => [[0, 'healingLight', { at: [0, 0, 0.5], seconds: 4 }]],
  splitBolt: ([foe, ...foes]) => [[0, 'splitBolt', { foe, foes, element: 'fire' }]],
  lingeringGround: ([foe]) =>
    ['fire', 'frost', 'shock', 'poison', 'magic'].map((element) => [
      0,
      'lingeringGround',
      { at: foe.ai.feet, seconds: 4, element },
    ]),
  constellation: (foes) => [
    ...foes.map((foe, index) => [index * 0.5, 'constellation', { count: index + 1, at: foe.ai.feet, seconds: 30 }]),
    [3, 'constellation', { count: 0, foes }],
  ],
  restlessDead: ([foe, , third]) => [
    [0, 'restlessDead', { at: [-1, 0, 2], foe, seconds: 8 }],
    [1.5, 'restlessDead', { foe: third, seconds: 6.5 }],
  ],
  tornado: () => [[0, 'tornado', { seconds: 3 }]],
  fireTornado: () => [[0, 'fireTornado', { seconds: 2 }]],
  dragonBreath: () => [[0, 'dragonBreath', { seconds: 1.5 }]],
  basaltWave: () => [[0, 'basaltWave', {}]],
  stoneGaze: () => [[0, 'stoneGaze', {}]],
  smokescreen: () => [[0, 'smokescreen', { seconds: 5 }]],
  burning: ([foe]) => [[0, 'burning', { foe, seconds: 5 }]],
  turnsToStone: ([foe]) => [[0, 'turnsToStone', { foe }]],
});
