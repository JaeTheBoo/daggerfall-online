// The virtue level-up on the classic skin: level 5, all stats 50, a purse of 12 with two points in Strength and the
// cursor on Willpower, OK pressed with points left (the refusal line shown).
import { canvasWindow } from './intro-canvas.js';
import { VirtueLevelUpScreen } from '/src/ui/virtueLevelUp.js';

export async function mount() {
  const settings = { attributePoints: 12, maxUpdatableAttribute: 3, allowLuckIncrease: true, luckIncreaseCost: 2,
    primarySkillsImpact: 3, majorSkillsImpact: 2, minorSkillsImpact: 1, maxAttributeIncrease: 5 };
  await canvasWindow(async () => {
    const entity = { level: 4, pendingLevel: 5, readyToLevelUp: true, levelRollUp: 7,
      stats: { strength: 50, intelligence: 50, willpower: 50, agility: 50, endurance: 50, personality: 50, speed: 50, luck: 50 } };
    const s = new VirtueLevelUpScreen(entity, { settings, fanfare: false });
    s.input('plus'); s.input('plus');
    s.input('down'); s.input('down');
    s.input('confirm');
    return s;
  });
}
