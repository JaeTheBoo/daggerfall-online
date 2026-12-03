// The sheet a seat's melee blows are rolled from, and a foe's blows at it. A seat whose realm record the server holds
// stands on the record's sheet. One with none stands on a fresh character at the level its token signs, every skill
// at what Daggerfall gives a class character of that level (DFU EnemyEntity.SetEnemyCareer), and the hello's claim
// may only lower it. A client can make the service refuse its read, so a judged character refused its record stands
// on the stock sheet, and no claim makes a seat stronger. A record that comes after the welcome becomes the sheet.
import { stockSheet } from './character.js';
import { skillsLevel } from '../../src/characters/enemy/enemyEntity.js';
import { createWeapon } from '../../src/combat/enemyEquipment.js';
import { equipItem, EQUIP_SLOTS } from '../../src/systems/equip.js';
import { weaponSkillUsed, WEAPON_MATERIALS } from '../../src/characters/weapons.js';
import { SKILLS } from '../../src/systems/skills.js';
import { LEVEL_CAP } from '../../src/systems/levelCap.js';
import { armsTop, armsOk, siegeIsBow } from '../../src/net/siege/siegeRef.js';
import { readGsSheet, GS_SHEET_STATS } from '../../src/net/gsSheet.js';
import { wearLayer, layerLevel } from './seatLayer.js';

/**
 * The most material a claimed weapon stands at. The token signs the pack's best reach, not its material: Steel and
 * Silver share a reach, and a small blade of a high material has the reach of a big one of a low material. Every
 * lawful weapon is Iron at least, so an Iron one passes no material gate, to-hit or Silver bonus that the pack's
 * best would not.
 */
export const CLAIM_MATERIAL_MOST = WEAPON_MATERIALS.Iron;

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

/** A realm character the judge has seen: its token signs arms, which the judge writes only beside a record. */
const judged = (who) => who?.rc === 1 && armsOk(who?.wa);

/** A fresh character with bare hands at `level`, every skill at the class character's rule for that level. */
export function raisedSheet(level) {
  const sheet = stockSheet();
  sheet.level = level;
  sheet.skills = skillsLevel(level);
  return sheet;
}

/**
 * The claimed weapon, held to Iron and to the arms the token signs: the most reach any lawful weapon of the
 * character's judged pack has. A pack with a bow may owe that reach to the bow, so it signs no melee reach. With no
 * arms signed, a bow claimed, or a template no referee knows, the seat swings a bare hand. Each hold is said in `over`.
 */
function heldWeapon(claimed, arms, over) {
  if (!claimed) return null;
  const [template, material] = claimed;
  if (!armsOk(arms) || arms[1] === 1 || siegeIsBow(template) || armsTop(template, 0) == null) {
    over.push(`weapon ${template}:${material} with no melee arms for it`);
    return null;
  }
  const held = Math.min(material, CLAIM_MATERIAL_MOST);
  if (armsTop(template, held) > arms[0]) {
    over.push(`weapon ${template}:${material} past arms ${arms[0]}`);
    return null;
  }
  if (held < material) over.push(`weapon ${template} material ${material} > ${held}`);
  const weapon = createWeapon(template, held, () => 0.5);
  weapon.poisonType = -1;
  return weapon;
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
 * Stands a seat with no record: on the stock sheet when the service refused the read of a judged character, which
 * has a record the client kept away, else on its claim, with a line for each part the server held.
 */
function standNoRecord(seat, { who, hello, refused, log }) {
  seat.sheetFrom = 'claim';
  seat.stock = refused && judged(who);
  if (seat.stock) {
    seat.sheet = stockSheet();
    log(`sheet: ${seat.name}'s read was refused, so it stands on the stock sheet`);
    return;
  }
  const { sheet, over } = claimedSheet(who, readGsSheet(hello?.sheet));
  seat.sheet = sheet;
  if (over.length) log(`sheet: ${seat.name} has no record, stood at level ${sheet.level}, held: ${over.join(', ')}`);
}

/**
 * Gives a welcomed seat its sheet for the read it got (createSeatSource): the record's, else the stock or the claimed
 * one. An answer the read hands in late (`read.late`) takes the seat over when it comes, unless the seat has left: a
 * new record becomes its sheet, and a refusal stands it as a refused read does. `seat.sheetFrom` says which it
 * stands on: 'record', or 'claim' for the stock and the claimed sheets alike, and `seat.stock` marks the stock one.
 * @param {any} seat @param {{ who: any, hello: { sheet?: unknown }, read: any, log: (line: string) => void }} deps
 */
export function standSheet(seat, { who, hello, read, log }) {
  // The species of the record's companions, whose blows the server rolls (allyBlows.js). A seat with none has none.
  seat.companions = read?.record?.companions ?? null;
  // The Renown its token signs: the online layer's health and magicka are laid on the record's sheet by it.
  seat.renown = layerLevel(who);
  if (read?.record?.sheet) {
    seat.sheet = read.record.sheet;
    seat.sheetFrom = 'record';
    seat.stock = false;
  } else standNoRecord(seat, { who, hello, refused: !!read?.refused, log });
  wearLayer(seat);
  read?.late?.then((answer) => {
    if (!answer || seat.left) return;
    const sheet = answer.record?.sheet;
    if (sheet && sheet !== seat.sheet) {
      seat.sheet = sheet;
      seat.sheetFrom = 'record';
      seat.stock = false;
      seat.companions = answer.record.companions ?? null;
      wearLayer(seat);
      log(`sheet: ${seat.name}'s record came after the welcome and is its sheet now`);
    } else if (!sheet && answer.refused) standNoRecord(seat, { who, hello, refused: true, log });
  });
}

/** A record read after the welcome, asked again for a seat that had none (seatUnread.js): it is the seat's sheet. */
export function takeRecord(seat, record) {
  seat.sheet = record.sheet;
  seat.sheetFrom = 'record';
  seat.stock = false;
  seat.companions = record.companions ?? null;
  wearLayer(seat);
}
