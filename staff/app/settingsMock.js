// Made-up answers for the Settings tab, in the shapes /v1/staff/config and /v1/staff/config/set answer, for a page asked
// to show made-up numbers. A save is kept for the page's life and changes nothing else; a role that is no Discord id is
// refused in the relay's own words, so the refusal can be seen too.

/** A made-up on-or-off relay setting, with what each value does. */
const switchSetting = (key, value, held, words, on, off) => ({
  system: 'relay',
  key,
  kind: 'switch',
  choices: ['on', 'off'],
  words,
  values: 'on or off',
  options: [{ value: 'on', words: on }, { value: 'off', words: off }],
  unset: 'The same as off.',
  value,
  held,
  fromVar: held ? null : value,
  editable: true,
});

/** What a made-up secret says it takes. */
const SECRET_VALUES = 'A secret. The page shows only whether it is set.';

/** A made-up Jewelcrafting switch, with what each value does. */
const partSetting = (key, value, words, on, off) => ({
  system: 'jewel',
  key,
  kind: 'choice',
  choices: ['on', 'dev', 'off'],
  words,
  values: 'on, dev, off',
  options: [{ value: 'on', words: on }, { value: 'dev', words: 'Only developers and Admins have it.' }, { value: 'off', words: off }],
  unset: 'The same as on.',
  value,
  held: value !== 'on',
  by: value === 'on' ? null : 'Mock Admin',
  at: null,
  editable: true,
});

/** A made-up group of settings the page only shows. */
const shownGroup = (server, serverName, state, settings) => ({
  id: `shown-${server}`,
  title: `Read only: ${serverName}`,
  state,
  note: 'The servers read these at start. This page shows them and cannot change them: a redeploy does.',
  settings,
});

/** A made-up setting the page only shows: no input, no button. */
const shownSetting = (key, where, value, words, values, unset) => ({
  system: 'shown',
  key,
  kind: 'text',
  words,
  values,
  options: [],
  unset,
  where,
  value,
  editable: false,
});

/** A fresh set of made-up settings. */
function mockGroups() {
  return [
    {
      id: 'relay',
      title: 'Relay',
      state: 'ok',
      settings: [
        { system: 'relay', key: 'grantMode', kind: 'choice', choices: ['off', 'measure', 'enforce'], words: 'The spawn grants law: measure counts, enforce refuses, off does nothing.', values: 'off, measure, enforce', value: 'measure', held: false, fromVar: 'measure', editable: true },
        switchSetting('egDrain', 'off', false, "Closes the Battlespire's road while a deploy drains it.", 'No new Elite Breach opens.', 'Elite Breaches open as usual.'),
        switchSetting('sdCollapse', 'on', true, "What breaking an Abyss Dungeon's Hour does.", 'The first party to break the Hour collapses the dungeon for everyone.', "Each party's win closes only its own Hour."),
        {
          system: 'relay',
          key: 'claims',
          kind: 'choice',
          choices: ['off', 'log', 'on'],
          words: "How the characters' homes answer a claimed gain of gold or pieces.",
          values: 'off, log, on',
          options: [
            { value: 'off', words: 'No claim rule runs. Every claim is paid.' },
            { value: 'log', words: 'Every claim is paid, and what each rule would say is counted.' },
            { value: 'on', words: 'A claim a rule refuses is held, not paid.' },
          ],
          unset: 'The same as off.',
          value: 'log',
          held: true,
          fromVar: null,
          editable: true,
        },
        { system: 'relay', key: 'gateRole', kind: 'text', words: "The Discord role the Dagon's Breach herald pings.", values: 'A Discord role id: 15 to 21 digits.', value: '111111111111111111', held: false, fromVar: '111111111111111111', editable: true },
        { system: 'relay', key: 'ownMode', kind: 'text', words: "Each value group's mode in the characters' homes. The account service keeps its own; change both.", values: 'page, measure, or pairs such as gold:measure', value: '', held: false, fromVar: null, editable: true },
        {
          system: 'relay',
          key: 'bossBody',
          kind: 'json',
          words: "The line a big boss fight's body count runs by. Unset, it counts nothing.",
          values: 'JSON {enforce, body: {depth, perS}, hull: {depth, perS}}, each number 0 to 10.',
          value: '{"enforce":true,"body":{"depth":1,"perS":0.05}}',
          held: true,
          fromVar: '',
          editable: true,
        },
      ],
    },
    {
      id: 'realm',
      title: 'Realm',
      state: 'ok',
      settings: [
        {
          system: 'realm',
          key: 'budget',
          kind: 'json',
          words: 'The wealth budget: the gold an hour of play may add at each level band, and whether going past it holds trade.',
          values: 'JSON {enforce, bands: [{upTo, rate, cap}]}.',
          value: { enforce: false, bands: [{ upTo: 10, rate: 2000, cap: 20000 }, { upTo: 99, rate: 6000, cap: 60000 }] },
          held: false,
          by: null,
          at: null,
          editable: true,
        },
      ],
    },
    {
      id: 'jewel',
      title: 'Jewelcrafting',
      state: 'ok',
      note: 'A switch works at once. One whose part is not in the game yet changes nothing.',
      settings: [
        partSetting('gemVeins', 'on', 'Gem veins and Amber Trees.', 'They stand in the world, and ore veins give no gems.', 'No new ones appear, and ore veins give gems again.'),
        partSetting('sockets', 'dev', 'Sockets and Socket Kits.', 'Gear can gain sockets, and kits can be made and used.', 'Nobody can try for a socket, or make or use a kit.'),
        {
          system: 'jewel',
          key: 'enemyGems',
          kind: 'text',
          words: 'The gems enemies drop, as a share of the odds before the release.',
          values: 'A whole number from 0 to 100, in per cent.',
          options: [{ value: '33', words: 'Enemies drop a third as many.' }],
          unset: 'The same as 33.',
          value: 33,
          held: false,
          by: null,
          at: null,
          editable: true,
        },
      ],
    },
    {
      id: 'limits',
      title: 'Status limits',
      state: 'ok',
      settings: [
        { system: 'limits', key: 'load.rps', kind: 'limit', words: 'Where the status tile for requests a second turns amber, then red.', values: 'Two numbers, 0 or more, amber no higher than red.', value: { amber: 200, red: 400 }, held: true, by: 'Mock Admin', at: 1, editable: true },
        { system: 'limits', key: 'players.tabs', kind: 'limit', words: 'Where the status tile for tabs at play turns amber, then red.', values: 'Two numbers, 0 or more, amber no higher than red.', value: { amber: null, red: null }, held: false, by: null, at: null, editable: true },
      ],
    },
    {
      id: 'restart',
      title: 'Needs a restart',
      state: 'ok',
      settings: [
        {
          system: 'restart',
          key: 'DISCORD_LOGIN',
          kind: 'choice',
          choices: ['only', 'on'],
          words: 'How players sign in.',
          values: 'only, on',
          options: [{ value: 'only', words: 'Discord is the one way in.' }, { value: 'on', words: 'Discord sign-in sits beside guest and password sign-in, for any Discord account.' }],
          unset: 'Discord sign-in is off.',
          value: 'only',
          held: false,
          where: 'account service',
          restart: { servers: ['account service'], words: 'Sign-in and saving stop for up to a minute, and this page reloads.' },
          editable: false,
          locked: "Each realm's deploy sets its way in, so only a redeploy changes this.",
        },
        {
          system: 'restart',
          key: 'GS_REACH',
          kind: 'choice',
          choices: ['bay', 'dungeons', 'indoors', 'all'],
          words: "How far the game server's rooms reach past the Bay's public dungeons.",
          values: 'bay, dungeons, indoors, all',
          options: [
            { value: 'bay', words: "The Bay's public dungeons only." },
            { value: 'dungeons', words: 'Private instances and whole public rooms too.' },
            { value: 'indoors', words: 'Buildings too.' },
            { value: 'all', words: "The open world's cells too." },
          ],
          unset: 'The same as bay.',
          value: 'bay',
          held: true,
          where: 'relay and game server',
          restart: { servers: ['game server', 'relay'], words: 'Every dungeon the game server runs starts again, and its players reconnect. Every player online is dropped and reconnects.' },
          editable: true,
          locked: null,
        },
      ],
    },
    shownGroup('accounts', 'account service', 'ok', [
      shownSetting('ACCOUNT_PROCS', 'account service', '2', 'How many worker processes serve the account service.', 'a whole number from 1, such as 8.', 'One worker.'),
      { ...shownSetting('ANTHROPIC_API_KEY', 'account service', null, 'The key the chat reviewer and Claude as staff call the AI with.', SECRET_VALUES, 'Nothing calls the AI.'), secret: true, isSet: true },
    ]),
    shownGroup('relay', 'relay', 'ok', [
      shownSetting('RELAY_PROCS', 'relay', '10', 'How many relay processes the box runs. Each holds its share of the rooms.', 'a whole number from 1, such as 16.', 'One process.'),
    ]),
    shownGroup('gs', 'game server', 'unread', [
      shownSetting('GS_WORKERS', 'game server', null, 'How many room workers the game server runs.', 'a whole number from 1, such as 24.', 'One worker.'),
      { ...shownSetting('GS_SOMETHING_NEW', 'game server', null, 'Set on this box, but not described here yet. Its value stays hidden, since it may be a secret.', '', ''), secret: true, isSet: true },
    ]),
  ];
}

/** The tab's made-up service: its answers, with each save kept. */
export function createSettingsMock() {
  const groups = mockGroups();
  const find = (system, key) => groups.flatMap((group) => group.settings).find((setting) => setting.system === system && setting.key === key);
  return {
    /** @param {string} path @param {any} body */
    answer(path, body = {}) {
      if (path === '/v1/staff/config') return { ok: true, status: 200, data: { groups: JSON.parse(JSON.stringify(groups)) } };
      if (path !== '/v1/staff/config/set') return { ok: false, error: 'not-found', status: 404 };
      const setting = find(body.system, body.key);
      if (!setting) return { ok: false, error: 'config-key', status: 400 };
      if (!setting.editable) return { ok: false, error: 'config-locked', status: 409 };
      if (setting.restart && body.restart !== true) return { ok: false, error: 'config-restart', status: 400 };
      if (setting.key === 'gateRole' && body.value !== null && !/^\d{15,21}$/.test(body.value)) {
        return { ok: true, status: 200, data: { ok: false, refused: "gateRole is a Discord role's id, 15 to 21 digits - not its name or its mention" } };
      }
      if (setting.system === 'relay' && body.value === null) {
        setting.held = false;
        setting.value = setting.fromVar ?? '';
      } else {
        setting.value = body.value;
        setting.held = true;
        if (setting.system !== 'relay') setting.by = 'Mock Admin';
      }
      return { ok: true, status: 200, data: { ok: true, system: setting.system, key: setting.key, value: setting.value } };
    },
  };
}
