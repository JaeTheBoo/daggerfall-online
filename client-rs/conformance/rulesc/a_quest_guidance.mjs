// quest/questGuidance.js against crates/dfo-rulesc/src/systems/quest/guidance.rs: fixtures/rulesc/a_quest_guidance.json.
// The readers: a stand's box is its `box`, an item's name its resource's `itemName`, a foe's name its `label`.
import * as G from '../../../src/systems/quest/questGuidance.js';
import { rulescCases } from './cases.mjs';

const { add, write } = rulescCases();
add('consts', [], [G.GUIDANCE_PREF, G.GUIDANCE_TIERS]);

const q = (o = {}) => ({ questComplete: false, ...o });
const behaviours = [
  null, {}, { targetQuest: q() }, { targetQuest: q({ questComplete: true }) }, { targetQuest: q({ questTombstoned: true }) },
  { targetQuest: q({ shelvedAt: 0 }) }, { targetQuest: q({ shelvedAt: null }) }, { targetQuest: null, targetResource: { parentQuest: q({ questComplete: true }) } },
  { targetResource: { parentQuest: q({ questComplete: 'yes' }) } }, { targetQuest: 0 },
];
add('questEnded', [behaviours], behaviours.map(G.questEnded));

const res = (o = {}) => ({ displayName: 'Res', itemName: 'Amulet', ...o });
const stands = [
  null, { active: true, behaviour: { questUID: 7, targetResource: res() }, box: { min: [0, 1, 2], max: [4, 9, 6] } },
  { active: true, behaviour: { questUID: '8', targetResource: res({ isPerson: true, displayName: '' }) }, box: { min: [1, 1, 1], max: [3, 3, 3] } },
  { active: true, behaviour: { questUID: 8, targetResource: res({ itemName: '' }) }, box: { min: [10, 0, 10], max: [12, 0, 14] } },
  { active: false, behaviour: { targetResource: res() }, box: { min: [0, 0, 0], max: [1, 1, 1] } },
  { active: true, dead: true, behaviour: { targetResource: res() }, box: { min: [0, 0, 0], max: [1, 1, 1] } },
  { active: true, behaviour: { targetResource: res({ isHidden: true }) }, box: { min: [0, 0, 0], max: [1, 1, 1] } },
  { active: true, behaviour: { targetResource: res(), targetQuest: q({ questComplete: true }) }, box: { min: [0, 0, 0], max: [1, 1, 1] } },
  { active: true, behaviour: { targetResource: res() }, box: { min: [0, 0, 0] } },
  { active: true, behaviour: { targetResource: res() } },
  { active: 1, behaviour: { questUID: null, targetResource: res({ isPerson: true, displayName: 'Npc' }) }, box: { min: [5, 5, 5], max: [5, 5, 5] } },
];
const foes = [
  null, { ai: { feet: [3, 0, 4] }, questBehaviour: { questUID: 8, targetResource: res() } },
  { ai: { feet: [30, 0, 40] }, questBehaviour: { questUID: 9, targetResource: res({ displayName: '' }) }, label: 'Orc' },
  { ai: { feet: [1, 1, 1] }, questBehaviour: { targetResource: null } }, { ai: { feet: [1, 1, 1] }, questBehaviour: { targetResource: { isHidden: true } } },
  { dead: true, ai: { feet: [1, 1, 1] }, questBehaviour: {} }, { ai: {}, questBehaviour: {} }, { ai: { feet: [2, 2, 2] } },
  { ai: { feet: [-5, 0, -5] }, questBehaviour: { targetQuest: q({ questTombstoned: true }) } },
];
const people = [
  null, { x: 1, y: 2, z: 3, questBehaviour: { questUID: 8, targetResource: res() } },
  { x: 1, y: 2, z: '3', questBehaviour: { targetResource: res() } }, { x: 1, y: 2, z: 3, active: false, questBehaviour: { targetResource: res() } },
  { x: 1, y: 2, z: 3, active: 0, questBehaviour: { targetResource: res({ displayName: null }) } },
  { x: 1, y: 2, z: 3, questBehaviour: { targetResource: res({ isDestroyed: true }) } }, { x: 6, y: 0, z: 8, questBehaviour: { questUID: 7, targetResource: res() } },
];
const readers = { boxOf: (s) => s.box, itemName: (s, r) => r.itemName, foeName: (f) => f.label };
for (const followedId of [null, '8', '7', 'x']) {
  const marks = G.dungeonQuestMarks({ stands, foes, people, followedId, ...readers });
  add('dungeonQuestMarks', [stands, foes, people, followedId], marks);
  for (const feet of [null, [0, 0, 0], [30, 0, 30], [6, 1, 8]]) add('questCompassPick', [marks, feet], G.questCompassPick(marks, feet));
}
add('questCompassPick', [[], [0, 0, 0]], G.questCompassPick([], [0, 0, 0]));

const views = [
  null, { id: 1, target: { building: { buildingKey: 5, mapId: 100 } } }, { id: '2', target: { building: { buildingKey: 5, mapId: '100' } } },
  { id: 3, target: { building: { buildingKey: '6', mapId: 100 } } }, { id: 4, target: { building: { buildingKey: 6, mapId: 100 } } },
  { id: 5, target: { building: { buildingKey: 0, mapId: 100 } } }, { id: 6, target: { building: { buildingKey: 7, mapId: 101 } } },
  { id: 7, target: { building: { buildingKey: 8, mapId: 4294967396 } } }, { id: null, target: { building: { buildingKey: 9, mapId: -4294967196 } } },
  { target: {} },
];
for (const mapId of [100, '100', null, undefined, 'x', 100.7]) {
  for (const f of [null, '2', '4', '1']) add('townQuestBuildings', [views, mapId === undefined ? '#undefined' : mapId, f], G.townQuestBuildings(views, mapId, f));
}
const sums = [null, {}, { position: [1, 2, 3] }, { position: [1, 2, 3], blockX: 2, blockY: 3 }, { position: [1, 2, 3], blockX: null, blockY: '2' }];
add('townBuildingLocal', [sums], sums.map((s) => G.townBuildingLocal(s, 4096 / 40)));
console.log(`a_quest_guidance: ${write('a_quest_guidance.json')} cases`);
