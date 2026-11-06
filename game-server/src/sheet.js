// The sheet a seat's melee blows are rolled from, and a foe's blows at it. A seat whose realm record the server holds
// stands on the record's sheet. One with none stands on a fresh character at the level its token signs, every skill
// at what Daggerfall gives a class character of that level (DFU EnemyEntity.SetEnemyCareer). The hello's claim may
// only lower that sheet: a client can keep its record from the server, so its word never makes a seat stronger. A
// record the read hands in after the welcome becomes the seat's sheet once it comes.
import { stockSheet } from './character.js';
import { skillsLevel } from '../../src/characters/enemy/enemyEntity.js';
import { createWeapon } from '../../src/combat/enemyEquipment.js';
import { equipItem, EQUIP_SLOTS } from '../../src/systems/equip.js';
import { weaponSkillUsed } from '../../src/characters/weapons.js';
import { SKILLS } from '../../src/systems/skills.js';
import { LEVEL_CAP } from '../../src/systems/levelCap.js';
import { armsTop, armsOk, siegeIsBow } from '../../src/net/siege/siegeRef.js';
import { readGsSheet, GS_SHEET_STATS } from '../../src/net/gsSheet.js';

/**
 * The level a seat with no record stands at: the token's `cl`, but only beside its `wa`. The judge writes both at
 * one checkpoint, so `cl` is then the level it trusts. Before a judged checkpoint `cl` is the level the client gave
 * at the character's birth, so the seat stands at 1, as does any character the token names no level for.
 * @param {{ cl?: number, wa?: [number, 0|1] }} who
 */
export function sheetLevel(who) {
  const signed = who?.cl;
  return armsOk(who?.wa) && Number.isInteger(signed) && signed >= 1 ? Math.min(signed, LEVEL_CAP) : 1;
}

/** A fresh character with bare hands at `level`, every skill at the class character's rule for that level. */
export function raisedSheet(level) {
  const sheet = stockSheet();
  sheet.level = level;
  sheet.skills = skillsLevel(level);
  return sheet;
}

/**
 * The claimed weapon, held to the arms the token signs: the most reach any lawful weapon of the character's judged
 * pack has. A weapon past it is taken down in material until it fits. With no arms signed, a bow, or a template no
 * referee knows, the seat swings a bare hand. Each hold is said in `over`.
 */
function heldWeapon(claimed, arms, over) {
  if (!claimed) return null;
  const [template, material] = claimed;
  if (!armsOk(arms) || siegeIsBow(template) || armsTop(template, 0) == null) {
    over.push(`weapon ${template}:${material} with no arms for it`);
    return null;
  }
  for (let held = material; held >= 0; held--) {
    if (armsTop(template, held) > arms[0]) continue;
    if (held < material) over.push(`weapon ${template} material ${material} > ${held}`);
    const weapon = createWeapon(template, held, () => 0.5);
    weapon.poisonType = -1;
    return weapon;
  }
  over.push(`weapon ${template}:${material} past arms ${arms[0]}`);
  return null;
}

/**
 * The sheet a seat with no record stands on, and what its claim said past it. A claimed skill or attribute under the
 * raised sheet's stands, since a character can be weaker than its level's rule; one over it is held there.
 * @param {{ cl?: number, wa?: [number, 0|1] }} who @param {{ sk: number[], st: number[], w: [number, number] | null } | null} claim
 */
export function claimedSheet(who, claim) {
  const sheet = raisedSheet(sheetLevel(who));
  const over = [];
  if (!claim) return { sheet, over };
  const weapon = heldWeapon(claim.w, who?.wa, over);
  if (weapon) {
    sheet.items = [weapon];
    equipItem(sheet, weapon, EQUIP_SLOTS.RightHand);
  }
  const top = /** @type {number} */ (sheet.skills);
  const ids = [weapon ? (weaponSkillUsed(weapon.templateIndex) ?? null) : null, SKILLS.HandToHand, SKILLS.CriticalStrike, SKILLS.Dodging];
  sheet.skillOverrides = {};
  ids.forEach((id, i) => {
    if (id == null) return;
    if (claim.sk[i] > top) over.push(`skill ${id} ${claim.sk[i]} > ${top}`);
    sheet.skillOverrides[id] = Math.min(claim.sk[i], sheet.skillOverrides[id] ?? top);
  });
  GS_SHEET_STATS.forEach((k, i) => {
    const most = sheet.stats[k];
    if (claim.st[i] > most) over.push(`${k} ${claim.st[i]} > ${most}`);
    sheet.stats[k] = Math.min(claim.st[i], most);
  });
  return { sheet, over };
}

/**
 * Gives a welcomed seat its sheet: the record's, else the claimed one, with a line for a claim it held. A record the
 * read hands in late (`read.late`) takes the seat's sheet over when it comes, unless the seat has left.
 * @param {any} seat @param {{ who: any, hello: { sheet?: unknown }, read: any, log: (line: string) => void }} deps
 */
export function standSheet(seat, { who, hello, read, log }) {
  if (read?.record?.sheet) seat.sheet = read.record.sheet;
  else {
    const { sheet, over } = claimedSheet(who, readGsSheet(hello?.sheet));
    seat.sheet = sheet;
    if (over.length) log(`sheet: ${seat.name} has no record, stood at level ${sheet.level}, held: ${over.join(', ')}`);
  }
  read?.late?.then((record) => {
    if (!record?.sheet || seat.left) return;
    seat.sheet = record.sheet;
    log(`sheet: ${seat.name}'s record came after the welcome and is its sheet now`);
  });
}
