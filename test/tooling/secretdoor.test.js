// The account service's secrets go from the repository's secrets to the box through one door: a key that runs one root
// command. The beta takes the Discord client secret; live takes the secrets of the services the beta leaves off too.
// The door and the workflows cannot run here as they do on a box, so these read them as text and run the command
// against a made-up box.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { mkdtempSync, mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { tmpdir } from 'node:os';
import { spawnSync } from 'node:child_process';

const read = (path) => readFileSync(new URL(`../../${path}`, import.meta.url), 'utf8').replace(/\r\n/g, '\n');
const door = read('infra/realm/secret-door.sh');
const workflows = { beta: read('.github/workflows/beta-discord-secret.yml'), live: read('.github/workflows/live-secrets.yml') };
const commandPath = /^PUT=(\S+)$/m.exec(door)?.[1];
const commandScript = door.slice(door.indexOf("<<'PUT'\n") + "<<'PUT'\n".length, door.indexOf('\nPUT\n'));
/** The names a bash array line of the command lists. */
const arrayOf = (name) => (new RegExp(`^${name}=\\(([^)]*)\\)$`, 'm').exec(commandScript)?.[1] ?? '').split(' ').filter(Boolean);
const LIVE_ONLY = arrayOf('LIVE_ONLY');
const RELAY_LIVE_ONLY = arrayOf('RELAY_LIVE_ONLY');

test('the door: its key runs one command with nothing else open, sudo lets the account run that command alone, and root owns the key line', () => {
  assert.ok(commandPath?.startsWith('/usr/local/sbin/'), 'the command lives outside the checkout the dfo user owns');
  assert.match(door, /printf 'restrict,command="sudo -n %s" %s\\n' "\$PUT" "\$DOOR_KEY"/);
  assert.match(door, /printf '%s ALL=\(root\) NOPASSWD: %s\\n' "\$DOOR_USER" "\$PUT"/);
  assert.match(door, /chown root:root "\$home\/\.ssh\/authorized_keys"/);
  assert.match(door, /visudo -cf \/etc\/sudoers\.d\/dfo-door\.new/, 'the sudoers line is checked before it moves in');
});

test('the command: a secret is written to the file and printed nowhere, and every check comes before a write', () => {
  // `${!said[*]}` is the names alone; `${said[...]}`, `$value` and `$line` hold a secret
  const prints = commandScript.split('\n').filter((line) => /\b(?:echo|printf)\b[^;\n]*(?:\$\{said\[|\$\{?(?:value|line)\b)/.test(line));
  assert.deepEqual(prints, [`    printf '%s=%s\\n' "$name" "\${said[$name]}" >> "$tmp"`]);
  assert.ok(commandScript.lastIndexOf('nothing changed"; exit 1') < commandScript.indexOf('mktemp'), 'every check comes before a write');
  assert.match(commandScript, /chmod 600 "\$tmp"\n {2}mv "\$tmp" "\$file"/, 'the file is whole and private before it takes the old one\'s place');
  assert.deepEqual(arrayOf('EVERY_REALM'), ['DISCORD_CLIENT_SECRET']);
});

test('the secrets live takes are the ones Cloudflare\'s Workers held that the box makes none of: the account service\'s six and the relay\'s herald webhook', () => {
  assert.deepEqual([...LIVE_ONLY].sort(), ['ANTHROPIC_API_KEY', 'DISCORD_BOT_TOKEN', 'PATREON_CLIENT_SECRET', 'PATREON_WEBHOOK_SECRET', 'STRIPE_SECRET_KEY', 'STRIPE_WEBHOOK_SECRET']);
  // the relay's other secret, GATE_SIGNING_KEY, and the account service's keys are the box's own (realm-stack.sh)
  assert.deepEqual(RELAY_LIVE_ONLY, ['GATE_DISCORD_WEBHOOK']);
});

test('the workflows: run by hand, each logs in as the door\'s account with the box\'s host key checked, runs no action, and echoes no secret', () => {
  assert.equal(/^DOOR_USER=(\S+)$/m.exec(door)?.[1], 'dfodoor');
  for (const [realm, workflow] of Object.entries(workflows)) {
    assert.match(workflow, /^ {2}workflow_dispatch:$/m, realm);
    assert.match(workflow, /"dfodoor@\$BOX_HOST"/, realm);
    assert.match(workflow, /-o StrictHostKeyChecking=yes -o UserKnownHostsFile="\$dir\/known_hosts"/, realm);
    assert.match(workflow, /trap 'rm -rf "\$dir"' EXIT/, `${realm}: the key file goes when the step ends`);
    assert.doesNotMatch(workflow, /set -x|echo[^\n]*\$\{?(?:!name|DOOR_KEY|DISCORD_CLIENT_SECRET)\b|^\s*- uses:|^\s+uses:/m, realm);
  }
  const live = workflows.live;
  assert.match(live, /BOX_HOST: \$\{\{ vars\.LIVE_BOX_HOST \}\}/, "live's own box");
  assert.match(live, /DOOR_KEY: \$\{\{ secrets\.LIVE_DOOR_SSH_KEY \}\}/, "live's own door key");
  const sent = /^\s+names=\(([^)]*)\)$/m.exec(live)?.[1].split(' ') ?? [];
  assert.deepEqual(sent, [...arrayOf('EVERY_REALM'), ...LIVE_ONLY, ...RELAY_LIVE_ONLY], 'it sends what the door takes');
  for (const name of sent) assert.match(live, new RegExp(`^ {10}${name}: \\$\\{\\{ secrets\\.${name} \\}\\}$`, 'm'), name);
  // the relay restarts only when asked, never by default: a restart drops every player
  assert.match(live, /^ {6}restart_relay:\n {8}description: "[^"]*drops every player[^"]*"\n {8}type: boolean\n {8}default: false$/m);
  assert.match(live, /if \[ "\$RESTART_RELAY" = true \]; then printf 'RESTART_RELAY=now\\n'; fi/);
});

const bashMissing = spawnSync('bash', ['--version']).status !== 0 && 'no bash here';

/**
 * Runs the command on a made-up box serving REALM, with INPUT on its input: `start` the account service's file,
 * `relayStart` the relay's (none when null). Answers its exit, its words, both files after, and the units it restarted.
 */
function runCommand(realm, input, start = 'KEPT=1\nDISCORD_CLIENT_SECRET=old-old-old-old-old\n', relayStart = 'RELAY_PEER_KEY=peer\n') {
  const box = mkdtempSync(join(tmpdir(), 'secret-door-')).replace(/\\/g, '/');
  try {
    mkdirSync(`${box}/srv/dfo/${realm}/secrets`, { recursive: true });
    writeFileSync(`${box}/srv/dfo/realm`, `${realm}\n`);
    writeFileSync(`${box}/srv/dfo/${realm}/secrets/account.env`, start);
    if (relayStart !== null) writeFileSync(`${box}/srv/dfo/${realm}/secrets/relay.env`, relayStart);
    writeFileSync(`${box}/restarts`, '');
    // chown and systemctl stand in for the box's own, as functions the command calls before any program.
    const standIns = `chown() { :; }\nsystemctl() { if [ "$1" = is-active ]; then echo active; else echo "$2" >> '${box}/restarts'; fi; }\n`;
    const script = commandScript.replace('set -euo pipefail\n', `set -euo pipefail\n${standIns}`).replaceAll('/srv/dfo/', `${box}/srv/dfo/`);
    writeFileSync(`${box}/put.sh`, script);
    const r = spawnSync('bash', [`${box}/put.sh`], { input, encoding: 'utf8' });
    const relayPath = `${box}/srv/dfo/${realm}/secrets/relay.env`;
    return {
      status: r.status,
      out: `${r.stdout}${r.stderr}`,
      file: readFileSync(`${box}/srv/dfo/${realm}/secrets/account.env`, 'utf8'),
      relayFile: relayStart === null ? null : readFileSync(relayPath, 'utf8'),
      restarts: readFileSync(`${box}/restarts`, 'utf8').split('\n').filter(Boolean),
    };
  } finally {
    rmSync(box, { recursive: true, force: true });
  }
}

test('the command: the beta takes a bare Discord secret as before, and refuses the secrets of the services it leaves off', { skip: bashMissing }, () => {
  const bare = runCommand('beta', 'abcdefghijklmnop_-QRST\n');
  assert.equal(bare.status, 0, bare.out);
  assert.equal(bare.file, 'KEPT=1\nDISCORD_CLIENT_SECRET=abcdefghijklmnop_-QRST\n');
  assert.doesNotMatch(bare.out, /abcdefghijklmnop/, 'the secret is printed nowhere');
  const refused = runCommand('beta', 'DISCORD_CLIENT_SECRET=abcdefghijklmnop\nSTRIPE_SECRET_KEY=sk_live_abcdefghijklmnop\n');
  assert.equal(refused.status, 1);
  assert.match(refused.out, /the beta realm takes no STRIPE_SECRET_KEY here: nothing changed/);
  assert.equal(refused.file, 'KEPT=1\nDISCORD_CLIENT_SECRET=old-old-old-old-old\n', 'one line it cannot take changes nothing');
});

test("the command: live takes its secrets by name, keeps the file's other lines, and refuses a value its file could not hold", { skip: bashMissing }, () => {
  const lines = ['DISCORD_BOT_TOKEN=MTIzNDU2Nzg5.abcdef.ghijklmnopqrstuvwxyz', 'STRIPE_WEBHOOK_SECRET=whsec_abc+def/ghi=jklmnop', 'DISCORD_CLIENT_SECRET=abcdefghijklmnop'];
  const put = runCommand('live', `${lines.join('\n')}\n`, 'KEPT=1\nSTRIPE_WEBHOOK_SECRET=whsec_old_old_old_old\n');
  assert.equal(put.status, 0, put.out);
  assert.equal(put.file, `KEPT=1\n${[lines[2], lines[0], lines[1]].join('\n')}\n`);
  assert.doesNotMatch(put.out, /ghijklmnop|whsec_/, 'no value is printed');
  for (const bad of ['STRIPE_SECRET_KEY=sk_live_has a space in it', 'ANTHROPIC_API_KEY=sk-ant-"quoted-value"', 'PATREON_CLIENT_SECRET=short', 'NOT_A_SECRET=abcdefghijklmnopqrst']) {
    const refused = runCommand('live', `DISCORD_CLIENT_SECRET=abcdefghijklmnop\n${bad}\n`);
    assert.equal(refused.status, 1, bad);
    assert.match(refused.out, /nothing changed/, bad);
    assert.equal(refused.file, 'KEPT=1\nDISCORD_CLIENT_SECRET=old-old-old-old-old\n', bad);
  }
  const twice = runCommand('live', 'DISCORD_BOT_TOKEN=abcdefghijklmnopqrst\nDISCORD_BOT_TOKEN=abcdefghijklmnopqrsu\n');
  assert.match(twice.out, /DISCORD_BOT_TOKEN came twice: nothing changed/);
  assert.equal(runCommand('live', '').status, 1, 'nothing read, nothing changed');
});

test("the command: live takes the relay's herald webhook into the relay's file, restarts the relay only when asked, and the beta takes none", { skip: bashMissing }, () => {
  const hook = 'https://discord.com/api/webhooks/123456789012345678/AbC-dEf_GhI-jkl';
  // with a secret of the account service's: each file takes its own, and the account service restarts at once
  const both = runCommand('live', `DISCORD_BOT_TOKEN=abcdefghijklmnopqrst\nGATE_DISCORD_WEBHOOK=${hook}\n`);
  assert.equal(both.status, 0, both.out);
  assert.equal(both.relayFile, `RELAY_PEER_KEY=peer\nGATE_DISCORD_WEBHOOK=${hook}\n`);
  assert.doesNotMatch(both.file, /GATE_DISCORD_WEBHOOK/, "the webhook is the relay's alone");
  assert.deepEqual(both.restarts, ['dfo-live-accounts'], 'the relay waits for its next start');
  assert.match(both.out, /the live relay reads it at its next start/);
  assert.doesNotMatch(both.out, /AbC-dEf|webhooks\/1/, 'the webhook is printed nowhere');
  // alone, and asked to restart: the relay restarts, the account service does not
  const now = runCommand('live', `GATE_DISCORD_WEBHOOK=${hook}\nRESTART_RELAY=now\n`, 'KEPT=1\n', `GATE_DISCORD_WEBHOOK=${hook.replace('AbC', 'Old')}\n`);
  assert.equal(now.status, 0, now.out);
  assert.equal(now.relayFile, `GATE_DISCORD_WEBHOOK=${hook}\n`, 'the old webhook is replaced, not doubled');
  assert.equal(now.file, 'KEPT=1\n');
  assert.deepEqual(now.restarts, ['dfo-live-relay.target']);
  // refused, each changing nothing: a URL that is no Discord webhook, a restart with no webhook, a restart word not
  // `now`, a box with no relay, and the beta
  const refusals = [
    ['live', 'GATE_DISCORD_WEBHOOK=https://example.com/api/webhooks/1/abc\n', /not a value its service gives/],
    ['live', 'DISCORD_BOT_TOKEN=abcdefghijklmnopqrst\nRESTART_RELAY=now\n', /RESTART_RELAY=now came with no relay secret/],
    ['live', `GATE_DISCORD_WEBHOOK=${hook}\nRESTART_RELAY=yes\n`, /RESTART_RELAY is now or absent/],
    ['beta', `GATE_DISCORD_WEBHOOK=${hook}\n`, /the beta realm takes no GATE_DISCORD_WEBHOOK here/],
    ['beta', 'abcdefghijklmnop_-QRST\nRESTART_RELAY=now\n', /the beta realm takes no RESTART_RELAY here/],
  ];
  for (const [realm, input, why] of refusals) {
    const refused = runCommand(realm, input);
    assert.equal(refused.status, 1, input);
    assert.match(refused.out, why, input);
    assert.deepEqual([refused.relayFile, refused.restarts], ['RELAY_PEER_KEY=peer\n', []], input);
  }
  const noRelay = runCommand('live', `GATE_DISCORD_WEBHOOK=${hook}\n`, 'KEPT=1\n', null);
  assert.equal(noRelay.status, 1);
  assert.match(noRelay.out, /the relay does not run on this box: nothing changed/);
  assert.deepEqual(noRelay.restarts, []);
});

/** The door's own test of a name list, as its `is_name_list` reads it. */
const NAME_LIST_FORM = '^([A-Z][A-Z0-9_]*_HANDLES|DISCORD_MODERATORS|OWNER_KEYS)=';

test('the name lists: live takes every one into the account service\'s file, empty ones too, and refuses a value its file could not hold', { skip: bashMissing }, () => {
  const lists = ['DEVELOPER_HANDLES=Alpha,Beta_2,Gamma-3', 'DISCORD_MODERATORS=123456789012345678:Alpha', 'OWNER_KEYS=Alpha:1c9fn-IJ_mmIwXev', 'BUILDER_HANDLES='];
  const put = runCommand('live', `${lists.join('\n')}\n`, 'KEPT=1\nDEVELOPER_HANDLES=Old\n');
  assert.equal(put.status, 0, put.out);
  assert.equal(put.file.split('\n').filter(Boolean).sort().join('\n'), ['KEPT=1', ...lists].sort().join('\n'), 'each list once, the old one replaced');
  assert.deepEqual(put.restarts, ['dfo-live-accounts']);
  assert.doesNotMatch(put.out, /Alpha|Gamma/, 'no handle is printed');
  for (const bad of ['MODERATOR_HANDLES=Two Words', 'MODERATOR_HANDLES="Quoted"', 'MODERATOR_HANDLES=Cash$Money', 'MODERATOR_HANDLES=Hash#Tag']) {
    const refused = runCommand('live', `${bad}\n`, 'KEPT=1\n');
    assert.equal(refused.status, 1, bad);
    assert.match(refused.out, /not a value its service gives: nothing changed/, bad);
    assert.equal(refused.file, 'KEPT=1\n', bad);
  }
});

test('the name lists: the beta takes the title lists it keeps from live and skips the rest, the staff lists among them', { skip: bashMissing }, () => {
  const put = runCommand('beta', 'abcdefghijklmnop_-QRST\nFOUNDER_HANDLES=Alpha,Beta\nDEVELOPER_HANDLES=Alpha\nDISCORD_MODERATORS=1234:Alpha\n');
  assert.equal(put.status, 0, put.out);
  assert.equal(put.file, 'KEPT=1\nDISCORD_CLIENT_SECRET=abcdefghijklmnop_-QRST\nFOUNDER_HANDLES=Alpha,Beta\n');
  assert.match(put.out, /the beta realm keeps no DEVELOPER_HANDLES: skipped/);
  assert.match(put.out, /the beta realm keeps no DISCORD_MODERATORS: skipped/);
});

test('the name lists the beta keeps are the ones its config keeps (realmConfigs.mjs BETA_TITLE_LISTS)', async () => {
  const { BETA_TITLE_LISTS } = await import('../../infra/realm/realmConfigs.mjs');
  assert.deepEqual(arrayOf('BETA_LISTS'), [...BETA_TITLE_LISTS]);
  assert.match(commandScript, /^is_name_list\(\) \{ \[\[ "\$1" =~ \^\[A-Z\]\[A-Z0-9_\]\*_HANDLES\$ \|\| "\$1" == DISCORD_MODERATORS \|\| "\$1" == OWNER_KEYS \]\]; \}$/m,
    `the workflows send what the door takes: ${NAME_LIST_FORM}`);
});

/** The lines of a workflow's script that read HANDLE_LISTS into `lists`, run in bash with `handleLists` as the secret. */
function listsAWorkflowSends(workflow, handleLists) {
  const reading = workflow.split('\n').filter((line) => /^ {10}(lists=|not_lists=|if \[ -n "\$lists" \] && \[ "\$not_lists")/.test(line));
  assert.equal(reading.length, 3, 'the three lines that read the lists');
  const script = `set -euo pipefail\n${reading.map((line) => line.trim()).join('\n')}\nprintf '%s' "$lists"\n`;
  const r = spawnSync('bash', ['-c', script], { env: { ...process.env, HANDLE_LISTS: handleLists }, encoding: 'utf8' });
  return { status: r.status, lists: r.stdout, out: `${r.stdout}${r.stderr}` };
}

test('the workflows: each sends HANDLE_LISTS from the secrets, drops its notes, and sends nothing when a line names no list', { skip: bashMissing }, () => {
  for (const [realm, workflow] of Object.entries(workflows)) {
    assert.match(workflow, /^ {10}HANDLE_LISTS: \$\{\{ secrets\.HANDLE_LISTS \}\}$/m, realm);
    assert.ok(workflow.includes(`grep -cvE '${NAME_LIST_FORM}'`), `${realm}: the door's own test of a list name`);
    assert.ok(workflow.includes(`if [ -n "$lists" ]; then printf '%s\\n' "$lists"; fi`), `${realm}: the lists go through the door`);
    const sent = listsAWorkflowSends(workflow, '# who holds what\r\nFOUNDER_HANDLES=Alpha,Beta\r\n\r\n  # a note\nOWNER_KEYS=Alpha:key\n');
    assert.equal(sent.status, 0, sent.out);
    assert.equal(sent.lists, 'FOUNDER_HANDLES=Alpha,Beta\nOWNER_KEYS=Alpha:key', realm);
    assert.equal(listsAWorkflowSends(workflow, '').lists, '', `${realm}: no lists, nothing extra`);
    for (const bad of ['FOUNDER_HANDLES=Alpha\nabcdefghijklmnop', 'STRIPE_SECRET_KEY=sk_live_abcdefghijklmnop', 'founder_handles=Alpha']) {
      const refused = listsAWorkflowSends(workflow, bad);
      assert.equal(refused.status, 1, `${realm}: ${bad}`);
      assert.match(refused.out, /lines that name no list: nothing sent/, `${realm}: ${bad}`);
      assert.doesNotMatch(refused.out, /Alpha|abcdefghijklmnop/, `${realm}: no value is printed`);
    }
  }
});
