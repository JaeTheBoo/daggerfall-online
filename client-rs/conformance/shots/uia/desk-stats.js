// The stats card's back for a fresh Breton Wanderer (the custom career of test/systems/auditcc_ui.test.js, chargen's
// own producers and starting kit), turned over, in a 420x560 pack-shell box at (270,20).
import { plusHost } from './desk-plus.js';
import { statFlip } from '/src/ui/statsCard.js';
import { buildCustomCareer } from '/src/systems/customClass.js';
import { createCharacter } from '/src/systems/chargen.js';
import { assignStartingGear } from '/src/systems/startingGear.js';
import { SKILLS } from '/src/systems/skills.js';
import { RACES } from '/src/systems/races.js';
import '/src/systems/loot/lootPowers.js';

export async function mount() {
  const host = plusHost();
  const career = buildCustomCareer({ name: 'Wanderer', hp: 12,
    skills: [SKILLS.LongBlade, SKILLS.Axe, SKILLS.CriticalStrike, SKILLS.BluntWeapon, SKILLS.Dodging, SKILLS.Jumping,
      SKILLS.ShortBlade, SKILLS.Archery, SKILLS.Running, SKILLS.Swimming, SKILLS.Climbing, SKILLS.Medical],
    stats: { strength: 50, intelligence: 50, willpower: 50, agility: 50, endurance: 50, personality: 50, speed: 50, luck: 50 } });
  const p = { isPlayer: true, reflexes: 2, items: [], activeEffects: [], gender: 'male', raceId: RACES.Breton };
  createCharacter(p, career, -1, { rolls: () => 0.5 });
  p.raceId = RACES.Breton;
  assignStartingGear(p, { isCustom: true, rolls: () => 0.25, torchesFromItems: false });
  const box = document.createElement('div');
  box.className = 'pack-shell';
  box.style.cssText = 'position:absolute;left:270px;top:20px;width:420px;height:560px;display:flex;flex-direction:column';
  host.append(box);
  const root = statFlip(document.createElement('div'), p);
  box.append(root);
  root.querySelector('.statflip-btn')?.click();
  await new Promise((r) => setTimeout(r, 1200));
  await document.fonts?.ready;
}
