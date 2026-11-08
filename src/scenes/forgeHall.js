// @ts-check
// THE FORGE HALL: the Test Room's review of the class foes the forge draws (systems/studioArt/forgeDressed.js). Each
// class on each body it has stands chained in front of the player, every one in a full suit of one metal and its
// class's weapon in the same metal, so a metal is seen on every class at once and from every side. The chain is the
// arena undercroft's (world/arena/arenaUndercroft.js chainTag): it stands still, nobody targets it, and a blow leaves it
// at 1 health. The console's `hall` command and the - and = keys drive it; `hall fight` lets the chain go.
import LOOKS from '../systems/studioArt/forgeLooks.json' with { type: 'json' };
import { ENEMY_BASICS, isClassEnemyId } from '../characters/enemy/enemyBasics.js';
import { armorOfMaterial, createWeapon, WEAPONS_ENUM } from '../combat/enemyEquipment.js';
import { ARMOR_MATERIAL } from '../systems/armorMaterials.js';
import { EQUIP_SLOTS, equipTableOf, getEquipSlot } from '../systems/equip.js';
import { chainTag } from '../world/arena/arenaUndercroft.js';
import { makeEnemiesHostile } from './hostCombat.js';
import { registerCommand } from '../systems/consoleCommands.js';
import { t } from '../systems/textManager.js';

/** Daggerfall's class foes: the Mage (128) to the City Watch (146). */
const FIRST_CLASS = 128, LAST_CLASS = 146;
/** The hall's metals, as the armour sets are made; each with its weapon's metal (leather and chain hold iron and steel). */
export const HALL_METALS = Object.freeze(['Leather', 'Chain', 'Iron', 'Steel', 'Silver', 'Elven', 'Dwarven', 'Mithril', 'Adamantium', 'Ebony', 'Orcish', 'Daedric']);
const WEAPON_METAL = Object.freeze({ Leather: 0, Chain: 1, Iron: 0, Steel: 1, Silver: 2, Elven: 3, Dwarven: 4, Mithril: 5, Adamantium: 6, Ebony: 7, Orcish: 8, Daedric: 9 });
/** A full suit: helm, both pauldrons, cuirass, gauntlets, greaves, boots. */
const HALL_ARMOUR = Object.freeze([107, 106, 105, 102, 103, 104, 108]);
const ARCHER = 141, LONG_BOW = 130, BATTLE_AXE = 127;
const SPACING_M = 2.5, NEAR_M = 6, ROW_M = 3.5;

/** Each class on each body the forge draws it as: its type, gender, class archive and the look's weapon. */
export function hallRoster(basics = ENEMY_BASICS, looks = LOOKS) {
  /** @type {{ type: number, gender: 'male' | 'female', archive: number, weapon: string }[]} */
  const out = [];
  for (let type = FIRST_CLASS; type <= LAST_CLASS; type++) {
    const row = /** @type {any} */ (basics)[type];
    if (!row || !isClassEnemyId(type)) continue;
    const seen = new Set();
    for (const gender of /** @type {const} */ (['male', 'female'])) {
      const archive = gender === 'female' ? row.femaleTexture : row.maleTexture;
      const look = /** @type {any} */ (looks.looks)[archive];
      if (!look || seen.has(archive)) continue;
      seen.add(archive);
      out.push({ type, gender, archive, weapon: look.weapon });
    }
  }
  return out;
}

/** The weapon a member holds: an archer's long bow, else its look's kind. @param {{ type: number, weapon: string }} member */
export const hallWeaponOf = (member) =>
  member.type === ARCHER ? LONG_BOW : member.weapon === 'axe' ? BATTLE_AXE : member.weapon === 'staff' ? WEAPONS_ENUM.Staff : WEAPONS_ENUM.Longsword;

/** Dress a foe in a full suit of `metal` and its weapon in the same metal, worn as equipEnemy lays a kit on; it drops
 *  nothing. @param {any} entity @param {{ type: number, weapon: string }} member @param {string} metal */
export function dressHallFoe(entity, member, metal) {
  entity.equip = null;
  const material = /** @type {any} */ (ARMOR_MATERIAL)[metal];
  const worn = HALL_ARMOUR.map((template) => armorOfMaterial(template, material));
  entity.weapon = createWeapon(hallWeaponOf(member), /** @type {any} */ (WEAPON_METAL)[metal]);
  entity.items = [];
  const slots = equipTableOf(entity);
  for (const item of [...worn, entity.weapon]) {
    const slot = getEquipSlot(entity, item);
    if (slot !== EQUIP_SLOTS.None && !slots[slot]) slots[slot] = item;
  }
}

/** Where member `i` of `n` stands: men in the near row, women behind, facing the player. */
export function hallPlace(/** @type {number[]} */ at, /** @type {number} */ yaw, /** @type {number} */ i, /** @type {number} */ n, /** @type {'male' | 'female'} */ gender) {
  const ahead = [Math.sin(yaw), Math.cos(yaw)], right = [Math.cos(yaw), -Math.sin(yaw)];
  const across = (i - (n - 1) / 2) * SPACING_M, out = NEAR_M + (gender === 'female' ? ROW_M : 0);
  return [at[0] + ahead[0] * out + right[0] * across, at[1], at[2] + ahead[1] * out + right[1] * across];
}

/** What the hall says. */
export const HALL_TEXT = Object.freeze({
  standing: (/** @type {string} */ metal) => t('testroom.hall.standing', 'The forge hall stands in {metal}. Press - or = to change the metal. Type hall in the console for more.', { metal }),
  usage: () => t('testroom.hall.usage', 'hall [metal name | next | prev | swing | hurt | fall | fight | stand]'),
  unknown: (/** @type {string} */ word) => t('testroom.hall.unknown', 'No metal called {word}. The metals are {metals}.', { word, metals: HALL_METALS.join(', ') }),
  about: () => t('testroom.hall.about', 'The Test Room\'s forge hall: change its metal, play a swing or a hurt, make it fall or fight.'),
});

/**
 * The hall over the street's pool. `stand()` stands it (again, in the metal chosen); `frame()` once a frame; `dispose()`
 * takes it down. @param {{ foes: any, player: any, cam: any, say: (line: string) => void, win?: any }} deps
 */
export function createForgeHall({ foes, player, cam, say, win = globalThis }) {
  const roster = hallRoster();
  /** @type {any[]} */
  let members = [];
  let metal = HALL_METALS.indexOf('Steel'), generation = 0;
  const live = () => members.filter((foe) => foe && !foe.dead && !foe._gone);

  function clear() {
    for (const foe of members) {
      if (!foe) continue;
      if (foe.dead) foes.removeCorpse?.(foe);
      else foes.removeFoe?.(foe);
    }
    members = [];
  }

  async function stand() {
    const gen = ++generation;
    clear();
    const origin = [player.pos[0], player.pos[1], player.pos[2]], facing = cam?.yaw ?? 0;   // in front of the player as they stand now
    const name = HALL_METALS[metal];
    const rows = { male: roster.filter((member) => member.gender === 'male'), female: roster.filter((member) => member.gender === 'female') };
    const made = await Promise.all(roster.map((member) => {
      const row = rows[member.gender], at = hallPlace(origin, facing, row.indexOf(member), row.length, member.gender);
      return Promise.resolve(foes.spawnFoe(member.type, at, {
        gender: member.gender, yaw: facing + Math.PI, level: 10, kit: (/** @type {any} */ entity) => dressHallFoe(entity, member, name),
        placed: true, transient: true, managed: true, loose: true, eliteFoe: false, champion: null, band: false,
      })).catch(() => null);
    }));
    if (gen !== generation) { for (const foe of made) if (foe) foes.removeFoe?.(foe); return; }
    members = made;
    members.forEach((foe, i) => {
      if (!foe) return;
      foe.entity.bout = chainTag(`forgehall:${i}`);
      foe.ai.isHostile = false;
    });
    console.log(`[testroom] the forge hall stands in ${name}: ${members.filter(Boolean).length} of ${roster.length}`);
    say(HALL_TEXT.standing(name));
  }

  /** Each standing member plays a one-shot (`striking`, `hurting`) as its pool would; the blow lands nowhere. */
  function play(/** @type {string} */ intent) {
    for (const foe of live()) {
      foe.mobile?.update?.(0, { [intent]: true }, foe.ai?.yaw ?? 0, foe.ai?.feet ?? foe.pos, player.pos);
      if (foe.mobile) { foe.mobile.doMeleeDamage = false; foe.mobile.shootArrow = false; }
    }
  }

  function setMetal(/** @type {number} */ i) {
    metal = (i + HALL_METALS.length) % HALL_METALS.length;
    stand();
  }

  /** The console's word. @param {string[]} args */
  function command(args) {
    const [word = '', ...rest] = args.map((a) => String(a).toLowerCase());
    if (word === 'next') return setMetal(metal + 1);
    if (word === 'prev') return setMetal(metal - 1);
    if (word === 'stand') return stand();
    if (word === 'swing') return play('striking');
    if (word === 'hurt') return play('hurting');
    if (word === 'fall') {
      for (const foe of live()) { foe.entity.bout = null; foes.damageFoe(foe, foe.entity.health, null, null, { fromPlayer: false, bypassShield: true }); }
      return;
    }
    if (word === 'fight') {
      const standing = live();
      for (const foe of standing) foe.entity.bout = null;
      makeEnemiesHostile(standing);
      return;
    }
    if (word === 'metal') {
      const want = rest.join(' ');
      const i = HALL_METALS.findIndex((known) => known.toLowerCase() === want);
      if (i < 0) return say(HALL_TEXT.unknown(want));
      return setMetal(i);
    }
    say(HALL_TEXT.usage());
  }
  registerCommand('hall', HALL_TEXT.about(), HALL_TEXT.usage(), (/** @type {string[]} */ args) => { command(args ?? []); return ''; });

  /** - and = step the metal, unless a text field has the keys. */
  const onKey = (/** @type {KeyboardEvent} */ e) => {
    const target = /** @type {any} */ (e.target);
    const typing = typeof target?.closest === 'function' && target.closest('input, textarea, [contenteditable]') != null;
    if (typing || e.ctrlKey || e.altKey || e.metaKey) return;
    if (e.code === 'Minus') setMetal(metal - 1);
    else if (e.code === 'Equal') setMetal(metal + 1);
  };
  win?.addEventListener?.('keydown', onKey, true);

  return {
    stand,
    command,
    /** The metal standing now. */
    metal: () => HALL_METALS[metal],
    members: () => members,
    frame() {},
    dispose() {
      generation++;
      clear();
      win?.removeEventListener?.('keydown', onKey, true);
    },
  };
}
