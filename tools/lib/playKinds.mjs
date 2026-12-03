// The three kinds of player a play tour sends out (test/tooling/playtour_*.test.js), each a character as the
// class builder and ten levels of play would leave one: a class of its own twelve skills, its primary skills
// high and the rest low, the stats its kind raises, and the kit its kind carries. A fighter wears chain and a
// shield and closes with a long blade; a ranger wears leather, shoots a long bow and keeps a short blade for
// close work; a mage wears nothing, carries a dagger and a book of the game's own spells. Each kind's brain
// plays to it, on what an honest page may do (tools/lib/playBot.mjs).
import { playerEntity } from '../../src/characters/playerEntity.js';
import { snapshotPlayer } from '../../src/systems/save/save.js';
import { SKILLS, SKILL_COUNT } from '../../src/systems/skills.js';
import { STAT_DEFAULT, buildCustomCareer, difficultyPoints } from '../../src/systems/customClass.js';
import { advDisAdjustment, parseCareerData } from '../../src/systems/specialAdvantages.js';
import { STAT_KEYS_ORDER } from '../../src/systems/chargen.js';
import { createWeapon, armorOfMaterial, ARMOR_ENUM, ARMOR_MATERIAL } from '../../src/combat/enemyEquipment.js';
import { WEAPONS } from '../../src/characters/weapons.js';
import { equipItem, EQUIP_SLOTS } from '../../src/systems/equip.js';
import { TEMPLATES } from '../../src/systems/item/itemKinds.js';
import { POTION_RECIPES, potionRecipeKey } from '../../src/systems/potionRecipes.js';
import { resurrectionSpell } from '../../src/systems/resurrect.js';
import { lawfulBirth } from './lawfulBirth.mjs';

/** The stock spells the tour casts, by their place in SPELLS.STD. */
export const SPELL = Object.freeze({
  wizardsFire: 7,
  shock: 8,
  freeAction: 10,
  fireball: 14,
  silence: 23,
  fireStorm: 25,
  medusasGaze: 35,
  spellResistance: 39,
  paralysis: 50,
  heal: 64,
});

/** The recipe of the potion named `name` (systems/potionRecipes.js). */
export const recipeOf = (name) => potionRecipeKey(POTION_RECIPES.find((r) => r.name === name).ingredients);

const S = SKILLS;
/**
 * Each kind: its class's twelve skills (three primary, three major, six minor), its magery, what its ten levels
 * raised of its stats, its health, its book and its kit.
 */
export const KINDS = Object.freeze({
  fighter: {
    className: 'Knight',
    twelve: [
      S.LongBlade,
      S.Dodging,
      S.CriticalStrike,
      S.Running,
      S.Medical,
      S.BluntWeapon,
      S.Jumping,
      S.Climbing,
      S.Swimming,
      S.Streetwise,
      S.Etiquette,
      S.Mercantile,
    ],
    magery: 'intInSpellPoints',
    stats: { strength: 85, endurance: 80, agility: 70, speed: 65 },
    health: 320,
    spells: [],
    kit: { blade: 'Longsword', armour: 'chain', shield: true, potions: { healing: 3, freeAction: 1 } },
  },
  ranger: {
    className: 'Ranger',
    twelve: [
      S.Archery,
      S.ShortBlade,
      S.Dodging,
      S.Running,
      S.Stealth,
      S.CriticalStrike,
      S.Jumping,
      S.Climbing,
      S.Swimming,
      S.Medical,
      S.Backstabbing,
      S.Streetwise,
    ],
    magery: 'intInSpellPoints',
    stats: { agility: 88, speed: 80, strength: 65, endurance: 62 },
    health: 240,
    spells: [],
    kit: {
      blade: 'Shortsword',
      armour: 'leather',
      bow: true,
      arrows: 300,
      volley: true,
      potions: { healing: 3, freeAction: 1 },
    },
  },
  mage: {
    className: 'Mage',
    twelve: [
      S.Destruction,
      S.Mysticism,
      S.Restoration,
      S.Alteration,
      S.Thaumaturgy,
      S.Illusion,
      S.ShortBlade,
      S.Dodging,
      S.Medical,
      S.Running,
      S.Etiquette,
      S.Mercantile,
    ],
    magery: 'intInSpellPoints3',
    stats: { intelligence: 100, willpower: 85, speed: 60, agility: 55 },
    health: 170,
    spells: [
      SPELL.shock,
      SPELL.wizardsFire,
      SPELL.fireball,
      SPELL.fireStorm,
      SPELL.spellResistance,
      SPELL.heal,
      SPELL.paralysis,
      SPELL.silence,
      SPELL.freeAction,
    ],
    kit: { blade: 'Dagger', potions: { healing: 2, restorePower: 3 } },
  },
});

/** A skill of a level-ten character, by where its class ranks it. */
const SKILL_AT = Object.freeze({ primary: 78, major: 62, minor: 45, other: 14 });
const ARMOUR = Object.freeze({
  chain: [
    ARMOR_MATERIAL.Chain,
    ['Cuirass', 'Greaves', 'Helm', 'Boots', 'Gauntlets', 'Left_Pauldron', 'Right_Pauldron'],
  ],
  leather: [ARMOR_MATERIAL.Leather, ['Cuirass', 'Greaves', 'Helm', 'Boots']],
});

/**
 * The save of a character of `kind`, as a page writes one. `opts` changes what a scenario needs changed: `level`,
 * `health`, `spells` more for its book, `resurrect` a Resurrection in it, `magic` its six schools set so, `kit`
 * more for its pack (`potions` by recipe name, `arrows`, `ring`: a worn piece, made by the stage).
 * @param {{ spellsByIndex: Map<number, any> }} files @param {keyof typeof KINDS} kind
 */
export function kindEntity(
  { spellsByIndex },
  kind,
  { name, level = 10, health = null, spells = [], resurrect = false, magic = null, kit = {} } = {},
) {
  const K = KINDS[kind];
  if (!K) throw new Error(`no such kind: ${kind}`);
  // the shared entity's equip table holds functions once anything has read it: each character builds its own
  const blank = { ...playerEntity };
  delete blank.equip;
  const e = Object.assign(Object.create(Object.getPrototypeOf(playerEntity)), structuredClone(blank));
  Object.assign(e, structuredClone(lawfulBirth({ skills: K.twelve, name: K.className })), {
    name,
    level,
    magicka: 1_000_000,
  });
  const picks = [{ primary: 'increasedMagery', secondary: K.magery }];
  const attributes = Object.fromEntries(STAT_KEYS_ORDER.map((k) => [k, STAT_DEFAULT]));
  e.career = parseCareerData(
    buildCustomCareer({
      name: K.className,
      hp: 25,
      skills: [...K.twelve],
      stats: attributes,
      points: difficultyPoints(25, advDisAdjustment(picks[0].primary, picks[0].secondary)),
    }),
    picks,
  );
  Object.assign(e.stats, K.stats);
  e.maxHealth = e.health = health ?? K.health;
  const rank = (id) =>
    K.twelve.indexOf(id) < 0
      ? 'other'
      : K.twelve.indexOf(id) < 3
        ? 'primary'
        : K.twelve.indexOf(id) < 6
          ? 'major'
          : 'minor';
  e.skills = Array.from({ length: SKILL_COUNT }, (_, id) => SKILL_AT[rank(id)]);
  if (magic != null)
    for (const id of [S.Destruction, S.Restoration, S.Illusion, S.Alteration, S.Thaumaturgy, S.Mysticism])
      e.skills[id] = magic;
  e.spells = [...new Set([...K.spells, ...spells])].map((i) => spellsByIndex.get(i)).filter(Boolean);
  if (resurrect) e.spells.push(resurrectionSpell());
  const blade = createWeapon(WEAPONS[K.kit.blade], 2, () => 0.5);
  // a blade that carries a technique's line, as a rolled blade of its tier may (`kit.technique` names it)
  if (kit.technique)
    Object.assign(blade, { rarity: 'rare', affixes: [{ id: 'technique', param: kit.technique, value: 1 }] });
  e.items = [blade];
  equipItem(e, blade, EQUIP_SLOTS.RightHand);
  const [material, pieces] = ARMOUR[K.kit.armour] ?? [0, []];
  for (const piece of pieces) {
    const worn = armorOfMaterial(ARMOR_ENUM[piece], material);
    e.items.push(worn);
    equipItem(e, worn);
  }
  if (K.kit.shield) {
    const shield = armorOfMaterial(ARMOR_ENUM.Kite_Shield, material);
    e.items.push(shield);
    equipItem(e, shield);
  }
  if (K.kit.bow) {
    // a bow that carries a Volley's line, as a rolled bow of its tier may
    const bow = createWeapon(WEAPONS.Long_Bow, 2, () => 0.5);
    if (K.kit.volley) Object.assign(bow, { rarity: 'rare', affixes: [{ id: 'technique', param: 'volley', value: 1 }] });
    e.items.push(bow);
  }
  const arrows = kit.arrows ?? K.kit.arrows;
  if (arrows)
    e.items.push(
      Object.assign(
        createWeapon(WEAPONS.Arrow, 0, () => 0.5),
        { stackCount: arrows },
      ),
    );
  for (const [potion, n] of Object.entries({ ...K.kit.potions, ...kit.potions }))
    if (n > 0)
      e.items.push({
        group: 'UselessItems1',
        templateIndex: TEMPLATES.Glass_Bottle,
        stackCount: n,
        potionRecipeKey: recipeOf(potion),
      });
  return e;
}

/** A kind's entity as its save's text. */
export const kindSaveOf = (e, modData = null) =>
  JSON.stringify(snapshotPlayer(e, { classicMinutes: e.classicMinutes, ...(modData ? { modData } : {}) }));

/** The foe the bot fights: `of` names it or picks it, or it is the nearest hostile one in sight on the bot's floor. */
const targetOf = (b, of) =>
  typeof of === 'string'
    ? of
    : typeof of === 'function'
      ? of(b)
      : (b.hostile((key) => b.sees(key) && Math.abs(b.feetOf(key)[1] - b.at()[1]) < 2.5)[0] ?? null);

/** A bottle when the bot is hurt past `share` of its health, one in three seconds at the most. */
function drinksWhenHurt(b, now, share = 0.45) {
  const e = b.entity;
  if (e.health >= e.maxHealth * share || now - (b.drankAt ?? -Infinity) < 3000) return false;
  if (!b.drink(recipeOf('healing'), 'health')) return false;
  b.drankAt = now;
  return true;
}

/** Held paralysed, the bot drinks its bottle of Free Action, if it has one, a second into the hold. */
function drinksWhenHeld(b, now, did) {
  if (!b.paralysed) return void (b.heldSince = null);
  b.heldSince ??= now;
  if (now - b.heldSince < 1000 || !b.drink(recipeOf('freeAction'))) return;
  did.freed = (did.freed ?? 0) + 1;
}

/**
 * How each kind plays a fight, as a brain for a bot: `of` names its foe (a key, a chooser, or the nearest in sight).
 * `did` counts what it did, by its name. The fighter closes and swings. The ranger shoots from where it stands,
 * steps back from a foe that comes near, looses a Volley when the ground allows one and draws its blade when the
 * foe is on it. The mage wards itself, casts a bolt and a blast from afar, a touch and an area up close, a hold
 * when it can, heals when hurt, drinks for magicka and falls back on its dagger when it has none. With `closes`
 * it walks into touch once it has cast two of each from afar, as a mage does at a foe a mate holds off.
 */
export const PLAYS = Object.freeze({
  fighter:
    (of = null, did = {}) =>
    (b, now) => {
      const k = targetOf(b, of);
      drinksWhenHurt(b, now);
      drinksWhenHeld(b, now, did);
      if (!k || b.feetOf(k) == null) return void (b.goal = null);
      const far = b.farOf(k);
      b.goal = far > b.play.meleeM - 0.3 ? b.feetOf(k) : null;
      if (far <= b.play.meleeM && b.swingAt(k, now)) did.swing = (did.swing ?? 0) + 1;
    },
  ranger:
    (of = null, did = {}, { keep = 9 } = {}) =>
    (b, now) => {
      const k = targetOf(b, of);
      drinksWhenHurt(b, now);
      drinksWhenHeld(b, now, did);
      if (!k || b.feetOf(k) == null) return void (b.goal = null);
      const far = b.farOf(k);
      const feet = b.feetOf(k);
      const here = b.at();
      // it backs off a foe inside its range, straight away from it, and stands once it has its distance
      if (far < keep - 2 && far > 1e-3 && b.cell)
        b.goal = [here[0] + ((here[0] - feet[0]) / far) * 4, here[1], here[2] + ((here[2] - feet[2]) / far) * 4];
      else b.goal = null;
      if (far <= b.play.meleeM) {
        if (b.swingAt(k, now)) did.swing = (did.swing ?? 0) + 1;
      } else if (b.volleys && !b.pageFlies && b.volleyAt(k, now)) did.volley = (did.volley ?? 0) + 1;
      else if (b.shootAt(k, now)) did.shot = (did.shot ?? 0) + 1;
    },
  mage:
    (of = null, did = {}, { holds = true, ward = true, closes = false } = {}) =>
    (b, now) => {
      const k = targetOf(b, of);
      const e = b.entity;
      const cast = (name, at = k) => {
        if (!b.cast(b.spell(SPELL[name]), at, now)) return false;
        did[name] = (did[name] ?? 0) + 1;
        return true;
      };
      drinksWhenHurt(b, now, 0.3);
      if (e.magicka < 40 && now - (b.pouredAt ?? -Infinity) > 3000 && b.drink(recipeOf('restorePower'), 'magicka'))
        b.pouredAt = now;
      // paralysis stops no cast: its own Free Action lets it go
      if (b.paralysed && cast('freeAction', null)) return;
      if (ward && !did.spellResistance && cast('spellResistance', null)) return;
      if (e.health < e.maxHealth * 0.5 && cast('heal', null)) return;
      if (!k || b.feetOf(k) == null) return void (b.goal = null);
      const far = b.farOf(k);
      b.goal = null;
      if (far <= b.play.touchM) {
        // a hold costs most of a pool: it is cast once, and only with enough left to fight on
        if (holds && !did.paralysis && e.magicka >= b.costOf(b.spell(SPELL.paralysis)) + 60 && cast('paralysis'))
          return;
        if ((did.shock ?? 0) <= (did.fireStorm ?? 0) ? cast('shock') : cast('fireStorm')) return;
        // nothing left to cast with, or silenced: the dagger
        if ((b.silenced || b.costOf(b.spell(SPELL.shock)) > e.magicka) && b.swingAt(k, now))
          did.swing = (did.swing ?? 0) + 1;
      } else if (far > 4 && !(closes && (did.wizardsFire ?? 0) >= 2 && (did.fireball ?? 0) >= 2)) {
        if ((did.wizardsFire ?? 0) <= (did.fireball ?? 0) ? cast('wizardsFire') : cast('fireball')) return;
      } else b.goal = b.feetOf(k);
    },
});
