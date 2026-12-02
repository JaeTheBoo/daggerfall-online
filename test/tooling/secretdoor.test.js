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
const door = read('infra/beta/secret-door.sh');
const workflows = { beta: read('.github/workflows/beta-discord-secret.yml'), live: read('.github/workflows/live-secrets.yml') };
const accountDeploy = read('.github/workflows/account-deploy.yml');
const commandPath = /^PUT=(\S+)$/m.exec(door)?.[1];
const commandScript = door.slice(door.indexOf("<<'PUT'\n") + "<<'PUT'\n".length, door.indexOf('\nPUT\n'));
/** The names a bash array line of the command lists. */
const arrayOf = (name) => (new RegExp(`^${name}=\\(([^)]*)\\)$`, 'm').exec(commandScript)?.[1] ?? '').split(' ').filter(Boolean);
const LIVE_ONLY = arrayOf('LIVE_ONLY');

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
  assert.deepEqual(prints, [`  printf '%s=%s\\n' "$name" "\${said[$name]}" >> "$tmp"`]);
  assert.ok(commandScript.lastIndexOf('nothing changed"; exit 1') < commandScript.indexOf('mktemp'), 'every check comes before a write');
  assert.match(commandScript, /chmod 600 "\$tmp"\nmv "\$tmp" "\$ENV_FILE"/, 'the file is whole and private before it takes the old one\'s place');
  assert.deepEqual(arrayOf('EVERY_REALM'), ['DISCORD_CLIENT_SECRET']);
});

test('the secrets live takes are the ones the account deploy puts on Cloudflare', () => {
  const put = new Set([...accountDeploy.matchAll(/^\s+([A-Z_]+): \$\{\{ secrets\.([A-Z_]+) \}\}$/gm)].filter((m) => m[1] === m[2]).map((m) => m[1]));
  put.delete('CLOUDFLARE_API_TOKEN');
  assert.deepEqual([...put].sort(), [...LIVE_ONLY].sort());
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
  assert.deepEqual(sent, [...arrayOf('EVERY_REALM'), ...LIVE_ONLY], 'it sends what the door takes');
  for (const name of sent) assert.match(live, new RegExp(`^ {10}${name}: \\$\\{\\{ secrets\\.${name} \\}\\}$`, 'm'), name);
});

const bashMissing = spawnSync('bash', ['--version']).status !== 0 && 'no bash here';

/** Runs the command on a made-up box serving REALM, with INPUT on its input. */
function runCommand(realm, input, start = 'KEPT=1\nDISCORD_CLIENT_SECRET=old-old-old-old-old\n') {
  const box = mkdtempSync(join(tmpdir(), 'secret-door-')).replace(/\\/g, '/');
  try {
    mkdirSync(`${box}/srv/dfo/${realm}/secrets`, { recursive: true });
    writeFileSync(`${box}/srv/dfo/realm`, `${realm}\n`);
    writeFileSync(`${box}/srv/dfo/${realm}/secrets/account.env`, start);
    // chown and systemctl stand in for the box's own, as functions the command calls before any program.
    const standIns = 'chown() { :; }\nsystemctl() { if [ "$1" = is-active ]; then echo active; fi; }\n';
    const script = commandScript.replace('set -euo pipefail\n', `set -euo pipefail\n${standIns}`).replaceAll('/srv/dfo/', `${box}/srv/dfo/`);
    writeFileSync(`${box}/put.sh`, script);
    const r = spawnSync('bash', [`${box}/put.sh`], { input, encoding: 'utf8' });
    return { status: r.status, out: `${r.stdout}${r.stderr}`, file: readFileSync(`${box}/srv/dfo/${realm}/secrets/account.env`, 'utf8') };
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
