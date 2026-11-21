// The PvP spell menu open for a fresh Breton Wanderer (the stats mount's character), two spells made: Damage (fire,
// icon 2) and Heal (icon 3). The store is written first, so the menu reads it as saved.
import { plusHost } from './desk-plus.js';
import { createPvpSpellMenu, savePvpStore } from '/src/ui/pvpSpellMenu.js';
import { buildCustomCareer } from '/src/systems/customClass.js';
import { createCharacter } from '/src/systems/chargen.js';
import { assignStartingGear } from '/src/systems/startingGear.js';
import { SKILLS } from '/src/systems/skills.js';
import { RACES } from '/src/systems/races.js';

export async function mount() {
  plusHost();
  const career = buildCustomCareer({ name: 'Wanderer', hp: 12,
    skills: [SKILLS.LongBlade, SKILLS.Axe, SKILLS.CriticalStrike, SKILLS.BluntWeapon, SKILLS.Dodging, SKILLS.Jumping,
      SKILLS.ShortBlade, SKILLS.Archery, SKILLS.Running, SKILLS.Swimming, SKILLS.Climbing, SKILLS.Medical],
    stats: { strength: 50, intelligence: 50, willpower: 50, agility: 50, endurance: 50, personality: 50, speed: 50, luck: 50 } });
  const p = { isPlayer: true, reflexes: 2, items: [], activeEffects: [], gender: 'male', raceId: RACES.Breton };
  createCharacter(p, career, -1, { rolls: () => 0.5 });
  assignStartingGear(p, { isCustom: true, rolls: () => 0.25, torchesFromItems: false });
  savePvpStore({ set: [], made: [{ id: 'damage', pick: 0, icon: 2 }, { id: 'heal', pick: null, icon: 3 }] });
  const menu = createPvpSpellMenu(() => [], { on: () => false }, p);
  menu.open();
  await document.fonts?.ready;
}
