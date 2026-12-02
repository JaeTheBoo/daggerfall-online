// The watch's leaves (infra/ops/ops-box.sh): a box the two watch boxes read without being their peer. These tests
// fail when a leaf's figures or logs stop reaching both boxes under the same labels, when a leaf runs a watch of its
// own, or when a box whose beta moved away still probes the beta's stopped services.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { mkdirSync, mkdtempSync, rmSync, writeFileSync, readFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { spawnSync } from 'node:child_process';

const opsBox = readFileSync(new URL('../../infra/ops/ops-box.sh', import.meta.url), 'utf8').replace(/\r\n/g, '\n');
const bashMissing = spawnSync('bash', ['--version']).status !== 0 && 'no bash here';

/**
 * A shell function's whole definition, from its name to the brace that closes it. A heredoc inside may close a brace
 * of its own at the start of a line, so the function's brace is the one a comment, an if or the next function follows.
 */
function functionText(name) {
  const found = new RegExp(`^${name}\\(\\) \\{\\n[\\s\\S]*?\\n\\}(?=\\n\\n(?:#|if |[a-z_]+\\(\\) \\{))`, 'm').exec(opsBox)?.[0];
  assert.ok(found, `ops-box.sh defines ${name}`);
  return found;
}

/** One command's branch, from its `if [ "$command_name" = NAME ]` to the `fi` that closes it. */
function commandBranch(name) {
  const found = new RegExp(`^if \\[ "\\$command_name" = ${name} \\]; then\\n([\\s\\S]*?)\\nfi$`, 'm').exec(opsBox)?.[1];
  assert.ok(found, `ops-box.sh has the ${name} command`);
  return found;
}

/** Runs the named functions in bash, after the lines that set them up, and returns what bash printed. */
function runFunctions(names, setup, call) {
  return spawnSync('bash', ['-c', [setup, ...names.map(functionText), call].join('\n')], { encoding: 'utf8' });
}

test('watch leaves: a box probes only the beta services that still start at boot', { skip: bashMissing }, () => {
  const folder = mkdtempSync(join(tmpdir(), 'opsleaf-'));
  try {
    writeFileSync(join(folder, 'relay.conf'), 'RELAY_PROCS=3\n');
    const probes = (enabled) =>
      runFunctions(
        ['unit_enabled', 'local_http_probes'],
        `BETA_DIRECTORY='${folder}'\nsystemctl() { case " ${enabled} " in *" $3 "*) return 0 ;; *) return 1 ;; esac; }`,
        'set -euo pipefail\nlocal_http_probes',
      );
    const running = probes('dfo-beta-relay@0 dfo-beta-relay@1 dfo-beta-relay@2 dfo-beta-accounts dfo-beta-gs');
    assert.equal(running.status, 0, running.stderr);
    assert.deepEqual(
      running.stdout.trim().split('\n').map((line) => line.split('|')[1]),
      ['relay process 0', 'relay process 1', 'relay process 2', 'account service', 'game server'],
    );
    const moved = probes('');
    assert.equal(moved.status, 0, 'a box whose beta moved away still writes its config');
    assert.equal(moved.stdout, '');
  } finally {
    rmSync(folder, { recursive: true, force: true });
  }
});

test('watch leaves: a leaf counts once both its certificate and its address are kept', { skip: bashMissing }, () => {
  const folder = mkdtempSync(join(tmpdir(), 'opsleaf-'));
  try {
    mkdirSync(join(folder, 'beta-box'));
    writeFileSync(join(folder, 'beta-box', 'cert.pem'), 'certificate\n');
    writeFileSync(join(folder, 'beta-box', 'ip'), '198.50.144.106\n');
    mkdirSync(join(folder, 'half-kept'));
    writeFileSync(join(folder, 'half-kept', 'cert.pem'), 'certificate\n');
    const leaves = runFunctions(['watched_leaves'], `LEAF_DIRECTORY='${folder}'`, 'watched_leaves');
    assert.equal(leaves.status, 0, leaves.stderr);
    assert.equal(leaves.stdout, 'beta-box 198.50.144.106\n');
    const none = runFunctions(['watched_leaves'], `LEAF_DIRECTORY='${join(folder, 'none')}'`, 'watched_leaves');
    assert.equal(none.stdout, '');
  } finally {
    rmSync(folder, { recursive: true, force: true });
  }
});

test("watch leaves: a leaf's name never takes the peer jobs' names", { skip: bashMissing }, () => {
  const named = (name) => runFunctions(['leaf_name_ok'], '', `leaf_name_ok '${name}'`).status === 0;
  for (const name of ['beta-box', 'b2']) assert.ok(named(name), name);
  for (const name of ['self', 'peer', 'Beta', '../x', '', '-x', 'a b']) assert.ok(!named(name), name);
});

test('watch leaves: both boxes read a leaf under the labels the alerts fold together', () => {
  const prometheus = functionText('write_prometheus_config');
  assert.match(prometheus, /watched_leaves \| while read -r leaf_name leaf_ip; do/);
  assert.match(
    prometheus,
    /- job_name: node-\$leaf_name\n {4}scheme: https\n {4}tls_config: \{ca_file: '\$LEAF_DIRECTORY\/\$leaf_name\/cert\.pem'\}/,
  );
  assert.match(prometheus, /targets: \['\$leaf_ip:\$EXPORTER_PORT'\]\n {8}labels: \{box: '\$leaf_name'\}/);
  // The alerts drop which box read a figure only for the jobs named node-*, so a leaf's job is one of them.
  assert.match(prometheus, /regex: 'node-\.\*', target_label: job, replacement: node/);
  const door = functionText('write_peer_logs_site');
  assert.match(door, /done < <\(watched_leaves\)/);
  assert.match(door, /trust_pool file \$\{trusted_certificates\[\*\]\}/);
  assert.match(functionText('write_main_caddy'), /if \[ -f "\$CADDY_DIRECTORY\/dfo-ops\/logs\.caddy" \]; then/);
  const watch = commandBranch('watch');
  assert.match(watch, /ufw allow from "\$leaf_ip" to any port "\$LOKI_PEER_PORT"/);
  assert.match(watch, /-checkip "\$leaf_ip"/);
});

test('watch leaves: a leaf runs no watch of its own, and its metrics answer its watchers alone', () => {
  const leaf = commandBranch('leaf');
  const packages = /apt-get -y -qq install([\s\S]*?)>\/dev\/null/.exec(leaf)?.[1] ?? '';
  const installs = (name) => new RegExp(`(^|\\s)${name}(\\s|$)`).test(packages);
  for (const name of ['prometheus-node-exporter', 'alloy']) assert.ok(installs(name), name);
  for (const name of ['prometheus', 'prometheus-alertmanager', 'prometheus-blackbox-exporter', 'grafana', 'loki', 'caddy']) {
    assert.ok(!installs(name), `a leaf installs no ${name}`);
  }
  assert.match(leaf, /ufw allow from "\$watcher_ip" to any port "\$EXPORTER_PORT"/);
  assert.doesNotMatch(leaf, /ufw allow "?\$EXPORTER_PORT/);
  assert.doesNotMatch(leaf, /write_main_caddy|watch\.caddy|grafana-server/);
  assert.match(leaf, /^ {2}write_collector_services$/m, 'a leaf runs the collectors the watch boxes run');
  assert.match(leaf, /^ {2}leaf_services=\(dfo-ops-units dfo-ops-database prometheus-node-exporter alloy\)$/m);
  for (const name of ['trust', 'github', 'discord', 'watch', 'unwatch']) {
    assert.match(commandBranch(name), /^ {2}refuse_on_leaf$/m, `${name} refuses a leaf`);
  }
});

test("watch leaves: a leaf's Alloy sends its journal to each watcher's door, under that watcher's certificate", () => {
  const alloy = functionText('write_leaf_alloy_config');
  assert.match(alloy, /for watcher_certificate in "\$WATCHER_DIRECTORY"\/\*\.pem; do/);
  assert.match(alloy, /url += "https:\/\/\$watcher_ip:\$LOKI_PEER_PORT\/loki\/api\/v1\/push"/);
  assert.match(alloy, /ca_file += "\$watcher_certificate"/);
  assert.doesNotMatch(alloy, /LOKI_ADDRESS/, 'a leaf keeps no Loki of its own');
  assert.match(commandBranch('leaf-trust'), /-checkip "\$watcher_ip"/);
});
