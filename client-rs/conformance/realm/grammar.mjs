// DFU's French grammar rules (systems/grammar/frenchGrammar.js) as the JS answers them. The rules keep the C#'s
// statics between texts, so the cases run in order on one state; the hero's and NPC's genders ride as arguments.
const { GrammarManager } = await import('../../../src/systems/textManager.js');
const FG = await import('../../../src/systems/grammar/frenchGrammar.js');

const isMale = (g) => g === 'male' || g === 'Male' || g === 0;
const texts = [
  'Bonjour', '{.le}{.MS}château', '{.le}{.FS}maison', '{.le}{.MP}chiens', '{.le}{.MS}homme', '{.le}{.MS}{.h}héros',
  '{.Le}{.FS}épée est là', 'Aller vers {.le}Paris', '{.un}{.FS}épée et {.un}{.MS}arc', '{.Un}{.MP}loups', '{.ce}{.MS}arbre',
  '{.ce}{.MS}livre', '{.Ce}{.FS}porte', '{.ce}{.FP}portes', '{.de}{.MS}roi', '{.de}{.FS}reine', '{.de}{.MS}or', '{.de}{.MP}gardes',
  '{.de}Daggerfall', '{.de}Anvil', '{.deit}or', '{.deit}{.MS}bois', '{.du}{.MS}pain', '{.Du}{.FS}eau', '{.du}{.FS}bière', '{.du}{.FP}pommes',
  '{.à}{.MS}roi', '{.à}{.FS}reine', '{.à}{.MS}ours', '{.à}{.MP}gardes', '{.à}Wayrest', '{.À}{.FS}tour', '{.mon}{.FS}épée', '{.ton}{.FS}lame',
  '{.son}{.MP}amis', '{.Mon}{.MS}cheval', '{.le}{.MS}{#beau#beaux#belle#belles#bel}arbre', '{.le}{#beau#beaux#belle#belles#bel}{.MS}arbre',
  '{.le}{#grand#grands#grande#grandes}{.FS}tour', '{#vieux#vieux#vieille#vieilles#vieil} {.MS}homme', 'Un {.MS}chat {#noir#noirs#noire#noires}',
  'Un {.FP}chattes {#noir#noirs#noire#noires}', '{He/She} est là', '{NPCGender?il#elle} parle', '{.le}{.MP}rats {IsPlural?court#courent}',
  'Il reste 1 {Number?jour#jours}', 'Il reste 5 {Number?jour#jours}', 'Il reste x {Number?jour#jours}', '{Number?jour#jours}',
  'Il reste -3 {Number?jour#jours}', 'Il reste +07 {Number?jour#jours}', 'Voir {xyz} ici', 'Voir {} ici', 'Garder {0} et {1}',
  'Le Grand Chêne Noir{.min}', 'Le Grand Chêne{.Min}', "Aller à L'Ouest{.min}", 'bonjour. ceci est{.Maj}', 'bonjour. ceci est.{.maj}',
  'oui{.Maj}', 'quoi? non!{.Maj}', 'un.{.Maj}', '{.de}{.le}{.MS}roi', '{.à}{.le}{.MP}gardes', 'Vers {.à}{.le}{.MS}nord', '{.le}{.h}',
  '{.le}{.MS}', '{.le}{.FS} ', '{.le}{.MS}arbre. {.le}{.FS}fleur', '{.le}la tour', "{.de}l'eau", '{.à}les murs', 'sans fin {', '{.le',
  '{#a#b#c#d}', '{.le}{.MP}{#x#y}', 'ÉCOLE {.le}{.FS}école', '{.Le}{.MS}', '{.ce}', '{.du}', '{.un}',
];
export default async function (rec) {
  FG._resetFrenchGrammarForTests();
  const rules = new FG.FrenchGrammarRules();
  const heroes = [null, 'male', 'female', 1];
  const npcs = [undefined, 'female', 0];
  texts.forEach((t, i) => {
    const hero = heroes[i % heroes.length];
    const npc = npcs[i % npcs.length];
    GrammarManager.heroGender = hero === null ? null : () => hero;
    GrammarManager.npcGender = () => npc;
    const heroMale = isMale(GrammarManager.heroGender?.()) || !GrammarManager.heroGender;
    const npcMale = isMale(GrammarManager.npcGender?.() ?? 'male');
    rec.call('process', (t) => rules.processGrammar(t), t, heroMale, npcMale);
  });
}
