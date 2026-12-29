// A character as its page plays it and the record a game server restores of it, and a room that counts its health with
// the page's own hosts beside it: for the tests that play blows through the page's own damage door.
import assert from 'node:assert/strict';
import { RoomVitals } from '../../game-server/src/seatVitals.js';
import { recordStats } from '../../game-server/src/character.js';
import { readGsVit, readGsHarm } from '../../src/net/gsWire.js';
import { createGsVitalsHost } from '../../src/scenes/gsVitalsHost.js';
import { playerEntity, hurtPlayer } from '../../src/characters/playerEntity.js';
import { setStruck } from '../../src/systems/sigil/sigilSetPowers.js';
import { snapshotPlayer } from '../../src/systems/save/save.js';
import { SKILLS } from '../../src/systems/skills.js';
import { createCharacter } from '../../src/systems/chargen.js';
import { buildCustomCareer } from '../../src/systems/customClass.js';
import { masterSkill } from '../../src/systems/masterSkills.js';
import { choosePath } from '../../src/systems/arcanePaths.js';
import { chooseMartialPath } from '../../src/systems/martialPaths.js';
import { legendaryById, applyRarity } from '../../src/systems/loot/lootRarity.js';
import { equipItem } from '../../src/systems/equip.js';
import { mintCondition } from '../../src/systems/item/itemTemplates.js';
import { createWeapon } from '../../src/combat/enemyEquipment.js';
import { computeEnchantmentMods } from '../../src/systems/enchantments.js';
import { computeEntityMods } from '../../src/systems/entityMods.js';
import { createGsMagicHost } from '../../src/scenes/gsMagicHost.js';
import { setPlayerDoor } from '../../src/systems/playerDoor.js';
import { lcg } from './servedRecord.mjs';

const ARENA2 = process.env.ARENA2_PATH;
const { LongBlade: LB, HandToHand: H2H, Illusion: ILL, Mysticism: MY } = SKILLS;
const STATS = {
  strength: 60,
  intelligence: 70,
  willpower: 60,
  agility: 60,
  endurance: 50,
  personality: 40,
  speed: 50,
  luck: 50,
};
const MINORS = [
  SKILLS.Dodging,
  SKILLS.Medical,
  SKILLS.Etiquette,
  SKILLS.Streetwise,
  SKILLS.Lockpicking,
  SKILLS.Swimming,
];
/** A legendary of `id`, identified. */
export function legendary(id) {
  const rec = legendaryById(id);
  const t = rec.templates[0];
  const base =
    rec.group === 'Weapons'
      ? createWeapon(t, 3, () => 0.5)
      : mintCondition({ group: rec.group, templateIndex: t, name: 'X', flags: 0 });
  return Object.assign(applyRarity(base, 'legendary', lcg(1), [rec]), { isIdentified: true });
}
/** The online page's mods, worked out as the page works them. */
export function online(fn) {
  const had = globalThis.location;
  globalThis.location = { search: '?online' };
  try {
    return fn();
  } finally {
    if (had === undefined) delete globalThis.location;
    else globalThis.location = had;
  }
}
/** A level-20 client entity with `martial` and `arcane` paths and `gear` (a Legendary's id, or a piece), and the record
 *  the server restores of it. */
export async function hero({ martial = null, arcane = null, gear = [] } = {}) {
  const data = { ...playerEntity };
  delete data.equip;
  const p = structuredClone(data);
  const career = buildCustomCareer({
    name: 'Knight',
    hp: 12,
    stats: STATS,
    skills: [LB, H2H, ILL, MY, SKILLS.Restoration, SKILLS.Alteration, ...MINORS],
  });
  createCharacter(p, career, -1, { rolls: () => 0.5 });
  p._online = true;
  p.level = 20;
  for (const id of [LB, H2H, ILL, MY]) {
    p.skills[id] = 100;
    masterSkill(p, id);
    p.skills[id] = 150;
  }
  if (arcane) assert.ok(choosePath(p, arcane).ok, arcane);
  if (martial) assert.ok(chooseMartialPath(p, martial).ok, martial);
  for (const worn of gear) {
    const it = typeof worn === 'string' ? legendary(worn) : worn;
    p.items.push(it);
    equipItem(p, it);
  }
  online(() => {
    computeEnchantmentMods(p);
    computeEntityMods(p);
  });
  const { sheet } = await recordStats(JSON.stringify(snapshotPlayer(p)), { arena2: ARENA2 });
  p.health = p.maxHealth;
  return { p, sheet };
}
/**
 * A room counting the seat of `sheet` under enforce, with the bank `bank` (BANK_MODES, its default unless given), the
 * client hosts of `p` beside it, and one blow's round trip. The room steps and the client lands the server's `gain`
 * frames before each report, as a running game does.
 */
export function table(p, sheet, { bank } = {}) {
  const lines = [];
  const room = {
    log: (l) => lines.push(l),
    key: 'dungeon:test',
    nowMs: 0,
    foes: [{ dead: false, ai: { isHostile: true, feet: [1, 0, 0] } }],
    rest: new Map(),
    bodies: [],
  };
  room.vitals = new RoomVitals(room, { mode: 'enforce', bank });
  const down = [];
  const seat = {
    account: 'acct-h',
    ci: 'r1',
    name: 'Hero',
    rid: 'relay0001',
    sheet,
    sheetFrom: 'record',
    level: sheet.level,
    sent: down,
    send: (f) => down.push(f),
    shadow: { anchored: true, motor: { pos: [0, 0, 0] } },
  };
  room.vitals.join(seat, { vt: true, signed: sheet.level }, 0);
  let clock = 0;
  const up = [];
  const host = createGsVitalsHost(
    { mode: 'dungeon' },
    {
      live: () => true,
      send: (f) => up.push(f) > 0,
      entity: p,
      now: () => clock,
      timers: { setTimeout: () => 1, clearTimeout() {} },
    },
  );
  host.welcome(true);
  const magic = createGsMagicHost({ mode: 'dungeon' }, { live: () => true, send: () => true, entity: p });
  setPlayerDoor({
    foes: () => [],
    feet: () => [0, 0, 0],
    hurtFoe() {},
    castOnPlayer() {},
    player: () => p,
    restore: (health) => void (p.health = Math.min(p.maxHealth, p.health + health)),
  });
  let landed = 0;
  const foe = { i: 0, entity: {} };
  const attacker = { name: 'an orc' };
  /** Sends whatever the client has to say at `t`, and the server reads it. */
  const report = (t) => {
    clock = t;
    room.vitals.step(t);
    for (const frame of down.slice(landed)) if (frame.t === 'gain') magic.gain(frame);
    landed = down.length;
    const before = up.length;
    host.pump(t);
    for (const f of up.slice(before)) room.vitals.report(seat, readGsVit(f), t);
  };
  /** One blow of `dmg` at `t`: rolled and counted by the server, landed by the client's door, then reported. */
  const blow = (dmg, t) => {
    const frame = { t: 'harm', i: 0, dmg };
    room.vitals.harm(seat, foe, dmg, t, frame);
    const harm = readGsHarm(frame);
    host.saw(harm, () => {
      setStruck(attacker, p, harm.dmg);
      hurtPlayer(p, harm.dmg);
    });
    report(t + 50);
  };
  return { room, seat, host, lines, down, up, blow, report };
}
