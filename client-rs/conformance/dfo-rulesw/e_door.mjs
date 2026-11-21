// src/scenes/hostCombat.js windupDoor (and feudNoteWord), against the Rust (crates/dfo-rulesw door).
//
// A stand-in foe winds up with a poise no blow fills, so the brain answers 'hold' and the blow's weight is read back
// off the meter (`taken`); the ledger's notes are read off the entity (the feud gate opened for every body). The brain
// itself (windupStruck's break and stagger) is held to the JS by dfo-rulesd's own run.
const src = '../../../src/';
const H = await import(`${src}scenes/hostCombat.js`);
const { setFeudGate, setFeudWeakTest } = await import(`${src}systems/feudLedger.js`);
const { weaponSkillUsed } = await import(`${src}characters/weapons.js`);
const { getItemHands, ITEM_HANDS } = await import(`${src}characters/equipTable.js`);
const { rulestCases, mulberry32 } = await import('./cases.mjs');

const { add, write } = rulestCases();
const rng = mulberry32(14141);
const pick = (a) => a[Math.floor(rng() * a.length)];
const pt = () => [rng() * 20 - 10, rng() * 3, rng() * 20 - 10];

let weakNow = false;
let weakAsked = 0;
setFeudGate(() => true);
setFeudWeakTest(() => { weakAsked++; return weakNow; });

const WEAPONS = [null, { templateIndex: 120 }, { templateIndex: 126 }, { templateIndex: 121 }, { templateIndex: 113 }, { templateIndex: 130 }, { templateIndex: 124 }, { templateIndex: 9999 }];
const hand = (w) => (w ? [Number.isInteger(w.templateIndex) ? weaponSkillUsed(w.templateIndex) : null, getItemHands(w) === ITEM_HANDS.Both] : null);
const TYPES = [0, 7, 20, 128, 140, 146];

for (let n = 0; n < 700; n++) {
  const state = pick(['windup', 'windup', 'windup', 'idle', 'none', 'overreach']);
  const origin = pt();
  const yaw = pick([0, 1, -2, 3.1, NaN, rng() * 6]);
  const mobileType = pick(TYPES);
  const watchful = rng() < 0.15;
  const entity = { revenant: rng() < 0.5 ? (watchful ? { edge: { watchful: true } } : {}) : undefined };
  const ai = { feet: pt(), height: pick([1.8, 2.2]), canAct: true };
  if (state !== 'none') ai._tac = state === 'windup' ? { state, blow: { kind: 'slam', origin, yaw, poise: 1e12 } } : state === 'overreach' ? { state, until: 1e12 } : { state };
  const f = { ai, entity, mobileType, quietVoice: rng() < 0.2 };
  const kind = pick(['melee', 'melee', 'arrow', 'spell', 'fall']);
  const round = rng() < 0.15;
  const who = pick(['me', 'me', 'peer', 'foe', 'nobody']);
  const weapon = pick(WEAPONS);
  const claws = rng() < 0.15;
  const wc = who === 'peer' && rng() < 0.7 ? { k: pick([0.5, 1, 1.4]), back: rng() < 0.5, weak: rng() < 0.3 } : null;
  const striker = who === 'foe' ? { entity: { weapon: pick(WEAPONS) }, mobileType: pick(TYPES) } : null;
  const from = rng() < 0.85 ? pt() : null;
  const damage = pick([0, 3, 10, 27.5, -2]);
  const weight = pick([0, 100, 350]);
  weakNow = rng() < 0.4;
  weakAsked = 0;
  const played = [];
  const opts = { kind, round, weapon, claws, weight, from, fromPlayer: who !== 'nobody' };
  if (who === 'peer') { opts.peer = true; if (wc) opts.wc = wc; }
  if (striker) opts.striker = striker;
  const word = H.windupDoor(f, damage, opts, { audio: { play3d: (clip, at, vol) => played.push([clip, at, vol]) }, rolls: () => 0.5 });
  add('windupDoor', [state, origin, yaw, mobileType, entity.revenant?.edge?.watchful === true, ai.feet, kind, round, who, hand(weapon), claws, wc,
    striker ? [hand(striker.entity.weapon), striker.mobileType] : null, from, damage, weakNow, !!entity.revenant, ai.height, f.quietVoice],
  [word ?? null, ai._tac?.blow?.taken ?? null, weakAsked, entity._feud ? [entity._feud.staggers, entity._feud.backHits] : null, played]);
}
console.log(`e_door: ${write('e_door.json')} cases`);
