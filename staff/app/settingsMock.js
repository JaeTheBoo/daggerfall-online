// Made-up answers for the Settings tab, in the shapes /v1/staff/config and /v1/staff/config/set answer, for a page asked
// to show made-up numbers. A save is kept for the page's life and changes nothing else; a role that is no Discord id is
// refused in the relay's own words, so the refusal can be seen too.

const switchSetting = (key, value, held, words) => ({ system: 'relay', key, kind: 'switch', choices: ['on', 'off'], words, values: 'on or off', value, held, fromVar: held ? null : value, editable: true });

/** A fresh set of made-up settings. */
function mockGroups() {
  return [
    {
      id: 'relay',
      title: 'Relay',
      state: 'ok',
      settings: [
        { system: 'relay', key: 'grantMode', kind: 'choice', choices: ['off', 'measure', 'enforce'], words: 'The spawn grants law: measure counts, enforce refuses, off does nothing.', values: 'off, measure, enforce', value: 'measure', held: false, fromVar: 'measure', editable: true },
        switchSetting('egDrain', 'off', false, "Shuts the Spire's road while a deploy drains it: no new Elite Breach opens."),
        switchSetting('sdCollapse', 'on', true, "The first party to break an Abyss Dungeon's Hour collapses it for everyone."),
        { system: 'relay', key: 'claims', kind: 'choice', choices: ['off', 'log', 'on'], words: 'How the homes answer gains: log pays and counts, on holds them.', values: 'off, log or on', value: 'log', held: true, fromVar: null, editable: true },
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
      id: 'limits',
      title: 'Status limits',
      state: 'ok',
      settings: [
        { system: 'limits', key: 'load.rps', kind: 'limit', words: 'Where the status tile for requests a second turns amber, then red.', values: 'Two numbers, 0 or more, amber no higher than red.', value: { amber: 200, red: 400 }, held: true, by: 'Mock Aedra', at: 1, editable: true },
        { system: 'limits', key: 'players.tabs', kind: 'limit', words: 'Where the status tile for tabs at play turns amber, then red.', values: 'Two numbers, 0 or more, amber no higher than red.', value: { amber: null, red: null }, held: false, by: null, at: null, editable: true },
      ],
    },
    {
      id: 'fixed',
      title: 'Needs a restart',
      state: 'ok',
      settings: [
        { system: 'fixed', key: 'DISCORD_LOGIN', kind: 'fixed', words: 'How players sign in. Read at start: changing it needs a restart or a redeploy.', values: '', value: 'only', where: 'account', editable: false },
        { system: 'fixed', key: 'CHAR_HOME', kind: 'fixed', words: 'Whether each realm character lives in its own home. Read at start: changing it needs a restart.', values: "Held in the relay's own config.", value: null, where: 'relay', editable: false },
      ],
    },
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
      if (!setting || !setting.editable) return { ok: false, error: 'config-key', status: 400 };
      if (setting.key === 'gateRole' && body.value !== null && !/^\d{15,21}$/.test(body.value)) {
        return { ok: true, status: 200, data: { ok: false, refused: "gateRole is a Discord role's id, 15 to 21 digits - not its name or its mention" } };
      }
      if (setting.system === 'relay' && body.value === null) {
        setting.held = false;
        setting.value = setting.fromVar ?? '';
      } else {
        setting.value = body.value;
        setting.held = true;
        if (setting.system !== 'relay') setting.by = 'Mock Aedra';
      }
      return { ok: true, status: 200, data: { ok: true, system: setting.system, key: setting.key, value: setting.value } };
    },
  };
}
