// systems/topicTree.js against crates/dfo-rulesd/src/systems/topic_tree.rs: scripted scenarios over stand-in quests
// (their resources as plain data both sides read) and a stand-in world; after every step the four lists, the save and
// the flags, and what the tree asked of the world.
import { TopicTree, getQuestInfoResourceType } from '../../../src/systems/topicTree.js';
import { getLocalizedFactionName } from '../../../src/systems/textManager.js';
import { rulesdCases } from './cases.mjs';
import { quiet } from './quest_kit.mjs';
import { INFO_FACTION_IDS } from '../../../src/systems/topicTree.js';

const { add, write } = rulesdCases();

const site = (mapId, buildingKey, buildingName, locationName = 'Daggerfall', regionName = 'Daggerfall') => ({
  mapId,
  buildingKey,
  buildingName,
  locationName,
  regionName,
});

function buildQuest(uid, q) {
  const resources = new Map();
  const quest = {
    uid,
    shelvedAt: q.shelved ? 5 : null,
    resources,
    getResource: (s) => resources.get(s?.name),
    getPlace: (s) => {
      const r = resources.get(s?.name);
      return r?.isPlace ? r : undefined;
    },
    getMessage: (id) => (id === 1005 ? (q.rumor ?? null) : null),
  };
  for (const r of q.resources) {
    const o = { symbol: { name: r.name }, parentQuest: quest, infoMessageID: 1, rumorsMessageID: 2 };
    o.getMessage = (id) => (id === 1 ? (r.info ?? null) : id === 2 ? (r.rumors ?? null) : null);
    if (r.kind === 'place') Object.assign(o, { isPlace: true, siteDetails: { ...r.site } });
    if (r.kind === 'item') Object.assign(o, { isItem: true, daggerfallUnityItem: r.item == null ? null : { name: r.item, templateIndex: -1 } });
    if (r.kind === 'person') {
      const p = r.person;
      Object.assign(o, {
        isPerson: true,
        isQuestor: p.isQuestor,
        questorData: { ...p.questorData },
        homeBuildingName: p.homeBuildingName,
        displayName: p.displayName,
        factionData: null,
        homeRegionIndex: p.homeRegionIndex,
        homeRegionName: p.homeRegionName,
        getAssignedPlaceSymbol: () => (p.assigned ? { name: p.assigned } : null),
        getHomePlace: () => (p.home ? { siteDetails: { ...p.home } } : null),
      });
    }
    if (r.kind === 'clock') o.isClock = true;
    resources.set(r.name, o);
  }
  return quest;
}

const ser = (list) =>
  list.map((it) => ({ ...it, listParentItems: it.listParentItems != null, listChildItems: it.listChildItems ? ser(it.listChildItems) : null }));

function run(name, scenario, ops) {
  const env = { ...scenario.env };
  const quests = new Map(Object.entries(scenario.quests).map(([uid, q]) => [Number(uid), buildQuest(Number(uid), q)]));
  const effects = [];
  const deps = {
    getQuest: (id) => quests.get(id) ?? null,
    getAllActiveQuestIds: () => scenario.active,
    currentRegionIndex: () => env.regionIndex,
    currentRegionName: () => env.regionName,
    currentLocationName: () => env.locationName,
    currentMapId: () => env.mapId,
    isPlayerInside: () => env.inside,
    isPlayerInsideCastle: () => env.castle,
    isPlayerInsideBuilding: () => env.insideBuilding,
    currentBuildingKey: () => env.buildingKey,
    getBuildingList: () => env.buildings.map((b) => ({ ...b })),
    exteriorBuildings: () => (env.exterior ? env.exterior.map(([factionId, buildingType]) => ({ factionId, buildingType })) : null),
    factionName: (id) => `Faction ${id}`,
    addOrReplaceQuestProgressRumor: (uid, m) => effects.push(['rumor', uid, m]),
    undiscoverBuilding: (k, n) => effects.push(['undiscover', k, n ?? null]),
    talkPartner: () => env.partner,
    onTopicListsUpdated: () => effects.push(['updated']),
  };
  const tree = new TopicTree(deps);
  const steps = [];
  // a field the step left as the one before is written '=' (the fixture stays small)
  const last = {};
  const keep = (k, v) => {
    const s = JSON.stringify(v);
    if (last[k] === s) return '=';
    last[k] = s;
    return v;
  };
  for (const [op, ...a] of ops) {
    let answer = null;
    quiet(() => {
      try {
        if (op === 'addForQuest') tree.addQuestTopicsForQuest(quests.get(a[0]));
        else if (op === 'add') {
          const q = quests.get(a[0]);
          const r = q?.resources.get(a[1]) ?? null;
          tree.addQuestTopicWithInfoAndRumors(a[0], r, a[1], a[2], a[3], a[4]);
        } else if (op === 'link') tree.dialogLinkForQuestInfoResource(a[0], a[1], 0, a[2], a[3]);
        else if (op === 'dialog') tree.addDialogForQuestInfoResource(a[0], a[1], 0, a[2]);
        else if (op === 'remove') tree.removeQuestInfoTopicsForSpecificQuest(a[0]);
        else if (op === 'force') tree.forceTopicListsUpdate();
        else if (op === 'assemble') tree.assembleTopicLists(a[0]);
        else if (op === 'reset') tree.resetNPCKnowledge();
        else if (op === 'env') Object.assign(env, a[0]);
        else if (op === 'isBuilding') answer = tree.isBuildingQuestResource(a[0], a[1]);
        else if (op === 'hint') tree.dictQuestInfo.get(a[0]).resourceInfo.get(a[1]).questPlaceResourceHintTypeReceived = a[2];
        else if (op === 'personKey') {
          const p = tree.getPersonResource(a[0], a[1]);
          answer = tree.getPersonBuildingKey(p);
        } else if (op === 'buildingType') answer = tree.getBuildingTypeForBuildingKey(a[0]);
        else if (op === 'buildingName') answer = tree.getBuildingNameForBuildingKey(a[0]);
        else if (op === 'checks') {
          const out = [];
          for (const it of [...tree.listTopicTellMeAbout, ...tree.listTopicPerson]) {
            if (it.questID) out.push(['know', it.key, tree.checkNPCcanKnowAboutTellMeAboutTopic(it)]);
            out.push(['same', it.key, it.questionType, tree.checkNPCisInSameBuildingAsTopic(it)]);
          }
          for (const g of tree.listTopicLocation)
            for (const it of g.listChildItems ?? []) out.push(['same', it.key, it.questionType, tree.checkNPCisInSameBuildingAsTopic(it)]);
          answer = out;
        } else if (op === 'save') answer = tree.getSaveData();
        else if (op === 'restore') tree.restoreSaveData(a[0]);
        else if (op === 'relink') tree.relinkQuestResources(quests.get(a[0]));
      } catch (e) {
        answer = { error: e.message };
      }
    });
    steps.push({
      answer,
      tell: keep('tell', ser(tree.listTopicTellMeAbout)),
      location: keep('location', ser(tree.listTopicLocation)),
      person: keep('person', ser(tree.listTopicPerson)),
      thing: keep('thing', ser(tree.listTopicThing)),
      save: keep('save', tree.getSaveData()),
      flags: [tree.rebuildTopicLists, tree.instantRebuildTopicListTellMeAbout, tree.instantRebuildTopicListLocation, tree.instantRebuildTopicListPerson, tree.instantRebuildTopicListThing],
      effects: effects.splice(0),
    });
  }
  add('run', [name, scenario, ops], steps);
}

const captions = Object.fromEntries(INFO_FACTION_IDS.map((id) => [id, getLocalizedFactionName(id, `Faction ${id}`)]));
add('captions', [], captions);
add('infoType', [], [{ isPerson: true }, { isPlace: true }, { isItem: true }, {}, null].map(getQuestInfoResourceType));

const person = (o) => ({
  isQuestor: false,
  questorData: { buildingKey: 0, mapID: 0, context: 0 },
  homeBuildingName: '',
  displayName: 'Anna',
  homeRegionIndex: -1,
  homeRegionName: '',
  assigned: null,
  home: null,
  ...o,
});

const town = [
  { name: 'The Red Fox', buildingType: 15, buildingKey: 11, yard: null },
  { name: 'The Blue Boar', buildingType: 15, buildingKey: 12, yard: null },
  { name: 'Smith', buildingType: 13, buildingKey: 13, yard: null },
  { name: 'House A', buildingType: 17, buildingKey: 21, yard: null },
  { name: 'House B', buildingType: 20, buildingKey: 22, yard: null },
  { name: 'Manor', buildingType: 21, buildingKey: 23, yard: null },
  { name: 'Castle', buildingType: 16, buildingKey: 0, yard: null },
  { name: 'Furniture', buildingType: 7, buildingKey: 31, yard: null },
  { name: 'Stables', buildingType: 9, buildingKey: 41, yard: 'stable' },
  { name: 'Dockside', buildingType: -1, buildingKey: 42, yard: 'docks' },
  { name: 'Twin', buildingType: 17, buildingKey: 50, yard: null },
  { name: 'Twin2', buildingType: 18, buildingKey: 50, yard: null },
  { name: 'Odd', buildingType: 0xfffd, buildingKey: 60, yard: null },
];
const env0 = {
  regionIndex: 0x11,
  regionName: 'Daggerfall',
  locationName: 'Daggerfall',
  mapId: 100,
  inside: false,
  castle: false,
  insideBuilding: false,
  buildingKey: -1,
  buildings: town,
  exterior: [[0x1a, 99], [0x28, 11], [5, 0x0f], [7, 0x2]],
  partner: null,
};
const quests = {
  7: {
    rumor: [{ text: 'news' }],
    resources: [
      { name: 'house', kind: 'place', site: site(100, 21, 'House A'), info: [{ t: 1 }], rumors: null },
      { name: 'house2', kind: 'place', site: site(100, 22, null), info: null, rumors: null },
      { name: 'far', kind: 'place', site: site(200, 77, '', 'Wayrest', 'Wayrest'), info: [{ t: 2 }], rumors: [{ t: 3 }] },
      { name: 'twin', kind: 'place', site: site(100, 50, 'Twin') },
      { name: 'ghost', kind: 'place', site: site(100, 999, 'Gone') },
      { name: 'anna', kind: 'person', person: person({ assigned: 'house', displayName: 'Anna' }), info: [{ t: 4 }] },
      { name: 'bob', kind: 'person', person: person({ isQuestor: true, questorData: { buildingKey: 0, mapID: 100, context: 1 }, homeBuildingName: 'Smith', displayName: 'Bob', homeRegionIndex: 3, homeRegionName: 'Wayrest' }), rumors: [{ t: 5 }] },
      { name: 'cara', kind: 'person', person: person({ assigned: 'far', displayName: 'Cara', homeRegionIndex: 17, homeRegionName: 'Daggerfall' }), info: [{ t: 6 }] },
      { name: 'dane', kind: 'person', person: person({ home: site(100, 21, 'House A'), displayName: 'Dane' }), info: [] },
      { name: 'eve', kind: 'person', person: person({ isQuestor: true, questorData: { buildingKey: 13, mapID: 300, context: 2 }, displayName: 'Eve' }) },
      { name: 'gem', kind: 'item', item: 'Ruby', info: [{ t: 7 }] },
      { name: 'none', kind: 'item', item: null, rumors: [{ t: 8 }] },
      { name: 'timer', kind: 'clock', info: [{ t: 9 }] },
    ],
  },
  9: {
    shelved: true,
    resources: [{ name: 'house', kind: 'place', site: site(100, 22, 'House B'), info: [{ t: 10 }] }],
  },
  12: {
    resources: [
      { name: 'manor', kind: 'place', site: site(100, 23, 'Manor') },
      { name: 'fred', kind: 'person', person: person({ assigned: 'manor', displayName: 'Fred' }), info: [{ t: 11 }] },
    ],
  },
};
const scenario = { quests, active: [7, 9, 12, 44], env: env0 };

run('flow', scenario, [
  ['force'],
  ['addForQuest', 7],
  ['add', 9, 'house', 1, [{ t: 10 }], null],
  ['add', 12, 'manor', 1, null, null],
  ['add', 12, 'fred', 2, [{ t: 11 }], null],
  ['add', 44, '', 1, null, null],
  ['add', 7, '', 1, null, null],
  ['force'],
  ['checks'],
  ['env', { inside: true, insideBuilding: true, buildingKey: 21, partner: { isStatic: true, nameNPC: 'Anna', buildingKey: 21 } }],
  ['force'],
  ['checks'],
  ['env', { castle: true, insideBuilding: false, partner: { isStatic: true, nameNPC: 'Bob', buildingKey: 0 } }],
  ['force'],
  ['checks'],
  ['env', { inside: false, castle: false, partner: null, regionName: 'Wayrest', regionIndex: 5, exterior: null }],
  ['force'],
  ['checks'],
  ['link', 7, 'house', 'anna', 2],
  ['link', 7, 'far', 'gem', 3],
  ['link', 7, 'house2', 'nothere', 1],
  ['link', 7, 'house2', 'x', 9],
  ['link', 7, 'nope', 'x', 1],
  ['link', 99, 'house', 'x', 1],
  ['link', 12, 'manor', null, 0],
  ['dialog', 7, 'house', true],
  ['dialog', 7, 'anna', false],
  ['dialog', 7, 'gem', true],
  ['dialog', 12, null, true],
  ['dialog', 12, 'nope', true],
  ['dialog', 99, 'x', true],
  ['hint', 7, 'house', 2],
  ['isBuilding', 100, 21],
  ['isBuilding', 100, 22],
  ['isBuilding', 100, 999],
  ['isBuilding', 5, 5],
  ['personKey', 7, 'anna'],
  ['personKey', 7, 'bob'],
  ['personKey', 7, 'eve'],
  ['personKey', 7, 'dane'],
  ['personKey', 7, 'house'],
  ['personKey', 7, ''],
  ['personKey', 7, 'zzz'],
  ['personKey', 55, 'anna'],
  ['buildingType', 21],
  ['buildingType', 50],
  ['buildingType', 777],
  ['buildingName', 13],
  ['buildingName', 50],
  ['buildingName', 777],
  ['reset'],
  ['assemble', true],
  ['save'],
  ['remove', 12],
  ['force'],
]);

const saved = {
  dictQuestInfo: [
    { questID: 7, resourceInfo: [
      { name: 'house', resourceType: 1, anyInfoAnswers: [{ t: 1 }], rumorsAnswers: null, availableForDialog: true, hasEntryInTellMeAbout: true, hasEntryInWhereIs: true, questPlaceResourceHintTypeReceived: 1, dialogLinkedLocations: [], dialogLinkedPersons: ['anna'], dialogLinkedThings: [] },
      { name: 'anna', resourceType: 2, anyInfoAnswers: [{ t: 4 }], rumorsAnswers: null, availableForDialog: true, hasEntryInTellMeAbout: true, hasEntryInWhereIs: true, questPlaceResourceHintTypeReceived: 0, dialogLinkedLocations: [], dialogLinkedPersons: [], dialogLinkedThings: [] },
      { name: 'gem', resourceType: 3, anyInfoAnswers: [{ t: 7 }], rumorsAnswers: null, availableForDialog: false, hasEntryInTellMeAbout: true, hasEntryInWhereIs: false, questPlaceResourceHintTypeReceived: 0, dialogLinkedLocations: [], dialogLinkedPersons: [], dialogLinkedThings: ['x'] },
      { name: 'anna', resourceType: 2, anyInfoAnswers: null, rumorsAnswers: [{ t: 12 }], availableForDialog: true, hasEntryInTellMeAbout: true, hasEntryInWhereIs: true, questPlaceResourceHintTypeReceived: 0, dialogLinkedLocations: [], dialogLinkedPersons: [], dialogLinkedThings: [] },
    ] },
    { questID: 88, resourceInfo: [{ name: 'x', resourceType: 1, anyInfoAnswers: null, rumorsAnswers: null, availableForDialog: true, hasEntryInTellMeAbout: false, hasEntryInWhereIs: true, questPlaceResourceHintTypeReceived: 0, dialogLinkedLocations: [], dialogLinkedPersons: [], dialogLinkedThings: [] }] },
    { questID: 12, resourceInfo: [] },
  ],
};
run('restore', scenario, [['restore', saved], ['force'], ['isBuilding', 100, 21], ['restore', null], ['restore', { dictQuestInfo: [] }]]);

// an empty town, a castle and no partner
run('bare', { quests: { 3: { resources: [{ name: 'p', kind: 'place', site: site(1, 0, null) }] } }, active: [3], env: { ...env0, buildings: [], exterior: [] } }, [
  ['force'],
  ['add', 3, 'p', 1, null, [{ r: 1 }]],
  ['assemble', false],
  ['env', { buildings: [{ name: 'Keep', buildingType: 16, buildingKey: 0, yard: null }], regionIndex: 0x37 }],
  ['force'],
  ['checks'],
]);

console.log(`quest_topic_tree: ${write('quest_topic_tree.json')} cases`);
