// quest/resourceBehaviour.js against crates/dfo-rulesd/src/systems/quest/resource_behaviour.rs: seeded behaviours
// (destroyed, shelved, ended, thrown-away quests; people hidden or gone; foes hidden, restrained, injured, dead, queued
// spells and items) driven a few ticks through stand-in hosts, every host call logged; and the click's direct half.
import { QuestResourceBehaviour } from '../../../src/systems/quest/resourceBehaviour.js';
import { rulesdCases, mulberry32 } from './cases.mjs';

const { add, write } = rulesdCases();
const rnd = mulberry32(404);
const b = (p) => rnd() < p;
const n = (k) => Math.floor(rnd() * k);

for (let k = 0; k < 500; k++) {
  const kind = ['person', 'foe', 'foe', 'item'][n(4)];
  const gone = b(0.1);
  const v = {
    destroyed: b(0.05),
    shelved: !gone && b(0.15),
    complete: !gone && b(0.15),
    gone,
    individualHome: b(0.2),
    questorHost: b(0.2),
    isQuestor: b(0.3),
    hidden: b(0.15),
    personDestroyed: b(0.1),
    kind,
    enemy: kind === 'foe' && b(0.9),
    health: [0, -3, 5, 10, 10, 10][n(6)],
    maxHealth: 10,
    effectManager: b(0.7),
    corpse: b(0.3),
    restrained: b(0.3),
    injured: b(0.5),
    death: b(0.2),
    kills: n(3),
    spawns: n(3),
    spells: b(0.2) ? null : n(4),
    items: n(3),
    state: { dead: b(0.3), spellPos: n(4), itemPos: n(3), restraint: b(0.2) },
    ticks: 1 + n(3),
  };
  const log = [];
  const enemy = v.enemy
    ? {
        currentHealth: v.health,
        maxHealth: v.maxHealth,
        setCurrentHealth(h) {
          log.push(`health:${h}`);
          this.currentHealth = h;
        },
        setNonHostile: () => log.push('nonhostile'),
        hasEffectManager: () => v.effectManager,
        assignSpellBundle: (s) => log.push(`spell:${s}`),
        hasCorpseLootContainer: () => v.corpse,
        addItemsToCorpse: () => log.push('corpse'),
        addItemsToEntity: () => log.push('entity'),
      }
    : null;
  const symbol = { name: 'x' };
  const resource = {
    symbol,
    isPerson: kind === 'person',
    isItem: kind === 'item',
    isFoe: kind === 'foe',
    isQuestor: v.isQuestor,
    isHidden: v.hidden,
    isDestroyed: v.personDestroyed,
    isRestrained: v.restrained,
    injuredTrigger: v.injured,
    deathTrigger: v.death,
    killCount: v.kills,
    spawnCount: v.spawns,
    spellQueue: v.spells == null ? null : Array.from({ length: v.spells }, (_, i) => i),
    itemQueueCount: v.items,
    getClonedItemQueue: () => [],
    setInjured() {
      log.push('injured');
    },
    incrementKills: () => log.push('kill'),
    uncoupleBehaviour: () => {},
    questResourceBehaviour: null,
  };
  const quest = {
    uid: 7,
    shelvedAt: v.shelved ? 100 : null,
    questComplete: v.complete,
    getResource: () => resource,
  };
  const machine = { beat: 0, getQuest: (uid) => (v.gone || uid !== 7 ? null : quest) };
  const host = { setActive: (a) => log.push(`active:${a}`), destroy: () => log.push('destroy'), enemy };
  const beh = new QuestResourceBehaviour(machine, host);
  beh.questUID = 7;
  beh.targetSymbol = symbol;
  beh.targetQuest = quest;
  beh.targetResource = resource;
  beh.enemy = enemy;
  beh.isComponentDestroyed = v.destroyed;
  beh.individualHome = v.individualHome;
  beh.questorHost = v.questorHost;
  beh.isFoeDead = v.state.dead;
  beh.foeSpellQueuePosition = v.state.spellPos;
  beh.foeItemQueuePosition = v.state.itemPos;
  beh.restraintApplied = v.state.restraint;
  const ticks = [];
  for (let t = 0; t < v.ticks; t++) {
    beh.update();
    ticks.push([...log.splice(0)]);
  }
  add('update', [v], [ticks, [beh.isFoeDead, beh.foeSpellQueuePosition, beh.foeItemQueuePosition, beh.restraintApplied]]);
}

for (let k = 0; k < 120; k++) {
  const v = {
    destroyed: b(0.1),
    target: b(0.8),
    shelved: b(0.2),
    complete: b(0.2),
    item: b(0.4),
    faction: b(0.5) ? n(500) : null,
    individual: b(0.5),
  };
  const log = [];
  const resource = {
    isItem: v.item,
    setPlayerClicked: () => log.push('click'),
    daggerfallUnityItem: {},
    isHidden: false,
  };
  const quest = { shelvedAt: v.shelved ? 1 : null, questComplete: v.complete };
  const machine = {
    beat: 0,
    quests: new Map(),
    isIndividualNPC: () => v.individual,
    deps: { giveItemToPlayer: () => log.push('give') },
  };
  const beh = new QuestResourceBehaviour(machine, { staticNpcFactionId: v.faction });
  beh.targetQuest = quest;
  beh.targetResource = v.target ? resource : null;
  beh.isComponentDestroyed = v.destroyed;
  const found = beh.doClick();
  add('click', [v], [found, log, resource.isHidden]);
}
console.log(`quest_resource_behaviour: ${write('quest_resource_behaviour.json')} cases`);
