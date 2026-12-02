#!/bin/bash
# Sets up a box's watch: Prometheus, Alertmanager, Loki and Grafana over this box and its peer, with Grafana served at
# PUBLIC_NAME behind GitHub sign-in. Each box keeps the whole picture, figures and logs, so when one is down the other
# still shows it. Run it as root from a copy of this folder. Safe to run again.
#   setup    (the default) installs and configures it all, from the five names in the line below
#   trust    reads the peer's certificate on stdin, then trades figures, logs and alerts with the peer under it
#   github   asks in the terminal for this box's GitHub OAuth app, then turns sign-in on: run it with ssh -t
#   discord  reads a Discord webhook URL, typed (run it with ssh -t) or piped, and sends the alerts there
#   sudo BOX_NAME=game-server PEER_NAME=ci-box PEER_IP=<ci box> PUBLIC_NAME=watch.<domain> GITHUB_USERS=<login> \
#     bash ops/ops-box.sh
set -euo pipefail
export DEBIAN_FRONTEND=noninteractive
# needrestart would restart services whose libraries an install touched, and a restarted runner loses its job.
export NEEDRESTART_SUSPEND=1

# Grafana, Loki and Alloy take Grafana Labs' updates on their own, each within this major version.
GRAFANA_MAJOR=13
LOKI_MAJOR=3
ALLOY_MAJOR=1
OPS_DIRECTORY=/etc/dfo-ops
TLS_DIRECTORY=$OPS_DIRECTORY/tls
BOX_SETTINGS=$OPS_DIRECTORY/box.env
GITHUB_SETTINGS=$OPS_DIRECTORY/grafana-github.env
DISCORD_WEBHOOK_FILE=$OPS_DIRECTORY/discord-webhook
CADDY_DIRECTORY=/etc/caddy
TEXTFILE_DIRECTORY=/var/lib/prometheus/node-exporter
LOKI_DIRECTORY=/var/lib/loki
EXPORTER_PORT=9100
PROMETHEUS_ADDRESS=127.0.0.1:9090
BLACKBOX_ADDRESS=127.0.0.1:9115
ALERTMANAGER_ADDRESS=127.0.0.1:9093
ALERTMANAGER_CLUSTER_PORT=9094
LOKI_ADDRESS=127.0.0.1:3100
LOKI_PEER_PORT=3101
ALLOY_ADDRESS=127.0.0.1:12345
GRAFANA_PORT=3000
RETENTION_TIME=90d
RETENTION_SIZE=10GB
LOG_RETENTION=720h
# The realm this box serves (infra/beta/realm.sh records it; a box with no record serves the beta), whose services
# the watch asks on the box itself.
REALM_DIRECTORY=/srv/dfo/$(cat /srv/dfo/realm 2>/dev/null || echo beta)
# Both realms' public names, as players reach them: "target|service". They follow DNS to whichever box serves them,
# so each box's watch asks after live and the beta wherever they run.
PUBLIC_HTTP_PROBES=(
  'https://daggerfalljs.dev/|live page'
  'https://relay.daggerfalljs.dev/health|live relay'
  'https://accounts.daggerfalljs.dev/v1/health|live accounts'
  'https://beta.daggerfalljs.dev/|beta page'
  'https://beta-relay.daggerfalljs.dev/health|beta relay'
  'https://beta-accounts.daggerfalljs.dev/v1/health|beta accounts'
)
PUBLIC_TLS_PROBES=('gs.daggerfalljs.dev:443|live game server' 'beta-gs.daggerfalljs.dev:443|beta game server')

[ "$(id -u)" = 0 ] || { echo "run it as root"; exit 1; }
command_name=${1:-setup}
script_dir=$(dirname "$(readlink -f "$0")")
public_ip=$(ip -4 route get 1.1.1.1 | awk '{ for (i = 1; i < NF; i++) if ($i == "src") print $(i + 1) }')

# Whether this box has the peer's certificate, and so trades figures, logs and alerts with it.
peer_trusted() {
  [ -s "$TLS_DIRECTORY/peer-cert.pem" ]
}

# Prints the probes of the realm's services on this box, read on the box itself: each relay process, the account
# service and the game server. A box that serves no realm prints none.
local_http_probes() {
  [ -f "$REALM_DIRECTORY/relay.conf" ] || return 0
  local relay_processes process_number
  relay_processes=$(sed -n 's/^RELAY_PROCS=//p' "$REALM_DIRECTORY/relay.conf")
  for process_number in $(seq 0 $((${relay_processes:-0} - 1))); do
    echo "http://127.0.0.1:$((8400 + process_number))/health|relay process $process_number"
  done
  echo 'http://127.0.0.1:8787/v1/health|account service'
  echo 'http://127.0.0.1:8790/health|game server'
}

# Prints a scrape job that has the blackbox exporter probe each "target|service|reach" line on stdin.
write_probe_job() {
  local job_name=$1 module=$2 target service reach
  cat <<EOF
  - job_name: $job_name
    metrics_path: /probe
    params: {module: [$module]}
    relabel_configs:
      - {source_labels: [__address__], target_label: __param_target}
      - {source_labels: [__param_target], target_label: instance}
      - {target_label: __address__, replacement: '$BLACKBOX_ADDRESS'}
    static_configs:
EOF
  while IFS='|' read -r target service reach; do
    printf "      - targets: ['%s']\n        labels: {service: '%s', reach: '%s', probed_from: '%s'}\n" \
      "$target" "$service" "$reach" "$BOX_NAME"
  done
}

# Writes prometheus.yml from the box's settings, and checks it before it replaces the one in use. The peer's
# metrics are read only once its certificate is trusted, since Prometheus refuses a config whose CA file is missing.
# Both boxes raise the same alerts, and the Alertmanager cluster sends an alert once only when both carry the same
# labels. So the alerts lose what differs between the boxes: which box read the figure, and which box probed.
write_prometheus_config() {
  local next_file probe
  next_file=$(mktemp)
  {
    cat <<EOF
# Written by infra/ops/ops-box.sh on each run: change the script, not this file.
global:
  scrape_interval: 15s
  evaluation_interval: 15s
rule_files:
  - $OPS_DIRECTORY/rules.yml
alerting:
  alert_relabel_configs:
    - {source_labels: [job], regex: 'node-.*', target_label: job, replacement: node}
    - {source_labels: [job, box], regex: 'node;(.+)', target_label: instance, replacement: '\$1'}
    - {action: labeldrop, regex: probed_from}
  alertmanagers:
    - static_configs:
        - targets: ['$ALERTMANAGER_ADDRESS']
scrape_configs:
  - job_name: prometheus
    static_configs:
      - targets: ['$PROMETHEUS_ADDRESS']
        labels: {box: '$BOX_NAME'}
  - job_name: alertmanager
    static_configs:
      - targets: ['$ALERTMANAGER_ADDRESS']
        labels: {box: '$BOX_NAME'}
  - job_name: node-self
    scheme: https
    tls_config: {ca_file: '$TLS_DIRECTORY/cert.pem'}
    static_configs:
      - targets: ['127.0.0.1:$EXPORTER_PORT']
        labels: {box: '$BOX_NAME'}
EOF
    if peer_trusted; then
      cat <<EOF
  - job_name: node-peer
    scheme: https
    tls_config: {ca_file: '$TLS_DIRECTORY/peer-cert.pem'}
    static_configs:
      - targets: ['$PEER_IP:$EXPORTER_PORT']
        labels: {box: '$PEER_NAME'}
EOF
    fi
    {
      for probe in "${PUBLIC_HTTP_PROBES[@]}"; do echo "$probe|public"; done
      local_http_probes | while IFS= read -r probe; do echo "$probe|local"; done
    } | write_probe_job probe-http http_ok
    for probe in "${PUBLIC_TLS_PROBES[@]}"; do echo "$probe|public"; done | write_probe_job probe-tls tls_open
  } > "$next_file"
  if ! promtool check config "$next_file" >/dev/null 2>&1; then
    promtool check config "$next_file" || true
    rm -f "$next_file"
    echo "the new prometheus.yml does not check: the one in use is kept"
    exit 1
  fi
  install -m 644 "$next_file" "$OPS_DIRECTORY/prometheus.yml"
  rm -f "$next_file"
}

# Writes alertmanager.yml, and checks it before it replaces the one in use. Without a Discord webhook the alerts
# stay on the boxes, in Grafana's alert list. An info alert, such as a reboot to make, repeats once a day.
write_alertmanager_config() {
  local next_file
  next_file=$(mktemp)
  cat > "$next_file" <<'EOF'
# Written by infra/ops/ops-box.sh on each run: change the script, not this file.
route:
  receiver: discord
  group_by: [alertname, box]
  group_wait: 30s
  group_interval: 5m
  repeat_interval: 12h
  routes:
    - matchers: ['severity="info"']
      receiver: discord
      repeat_interval: 24h
receivers:
  - name: discord
EOF
  if [ -s "$DISCORD_WEBHOOK_FILE" ]; then
    printf '    discord_configs:\n      - webhook_url_file: %s\n        send_resolved: true\n' "$DISCORD_WEBHOOK_FILE" \
      >> "$next_file"
    # Go templates, which the quoted heredoc keeps from the shell.
    cat >> "$next_file" <<'EOF'
        title: '{{ if eq .Status "firing" }}Firing{{ else }}Resolved{{ end }}: {{ .CommonLabels.alertname }}{{ with .CommonLabels.box }} on {{ . }}{{ end }}'
        message: '{{ range .Alerts.Firing }}- {{ .Annotations.summary }}{{ "\n" }}{{ end }}{{ range .Alerts.Resolved }}- Over: {{ .Annotations.summary }}{{ "\n" }}{{ end }}'
EOF
  fi
  if ! amtool check-config "$next_file" >/dev/null 2>&1; then
    amtool check-config "$next_file" || true
    rm -f "$next_file"
    echo "the new alertmanager.yml does not check: the one in use is kept"
    exit 1
  fi
  install -m 640 -o root -g prometheus "$next_file" "$OPS_DIRECTORY/alertmanager.yml"
  rm -f "$next_file"
}

# Writes Alertmanager's flags. Once the peer is trusted, the two Alertmanagers form one cluster over mutual TLS: each
# box raises every alert, and the cluster sends it once. Alone, the box sends what it raises.
write_alertmanager_service() {
  local cluster_flags='--cluster.listen-address='
  if peer_trusted; then
    cat > "$OPS_DIRECTORY/alertmanager-cluster.yml" <<EOF
tls_server_config:
  cert_file: $TLS_DIRECTORY/cert.pem
  key_file: $TLS_DIRECTORY/key.pem
  client_auth_type: RequireAndVerifyClientCert
  client_ca_file: $TLS_DIRECTORY/peer-cert.pem
tls_client_config:
  cert_file: $TLS_DIRECTORY/cert.pem
  key_file: $TLS_DIRECTORY/key.pem
  ca_file: $TLS_DIRECTORY/peer-cert.pem
EOF
    cluster_flags="--cluster.listen-address=0.0.0.0:$ALERTMANAGER_CLUSTER_PORT"
    cluster_flags+=" --cluster.advertise-address=$public_ip:$ALERTMANAGER_CLUSTER_PORT"
    cluster_flags+=" --cluster.peer=$PEER_IP:$ALERTMANAGER_CLUSTER_PORT"
    cluster_flags+=" --cluster.tls-config=$OPS_DIRECTORY/alertmanager-cluster.yml"
  fi
  install -d /etc/systemd/system/prometheus-alertmanager.service.d
  cat > /etc/systemd/system/prometheus-alertmanager.service.d/dfo-ops.conf <<EOF
[Service]
ExecStart=
ExecStart=/usr/bin/prometheus-alertmanager --config.file=$OPS_DIRECTORY/alertmanager.yml \
  --storage.path=/var/lib/prometheus/alertmanager/ --web.listen-address=$ALERTMANAGER_ADDRESS $cluster_flags
EOF
}

# Writes loki.yml, and checks it before it replaces the one in use. Loki answers on 127.0.0.1 alone: the peer's logs
# come in through Caddy's door (write_peer_logs_site). After the peer was down, it sends hours of logs at once, so
# the rate it may send at is well above the default.
write_loki_config() {
  local next_file
  next_file=$(mktemp)
  cat > "$next_file" <<EOF
# Written by infra/ops/ops-box.sh on each run: change the script, not this file.
auth_enabled: false
server:
  http_listen_address: ${LOKI_ADDRESS%:*}
  http_listen_port: ${LOKI_ADDRESS##*:}
  grpc_listen_address: 127.0.0.1
  grpc_listen_port: 9096
  log_level: warn
common:
  instance_addr: 127.0.0.1
  path_prefix: $LOKI_DIRECTORY
  storage:
    filesystem:
      chunks_directory: $LOKI_DIRECTORY/chunks
      rules_directory: $LOKI_DIRECTORY/rules
  replication_factor: 1
  ring:
    kvstore:
      store: inmemory
schema_config:
  configs:
    - from: 2026-11-01
      store: tsdb
      object_store: filesystem
      schema: v13
      index:
        prefix: index_
        period: 24h
limits_config:
  retention_period: $LOG_RETENTION
  ingestion_rate_mb: 16
  ingestion_burst_size_mb: 32
compactor:
  working_directory: $LOKI_DIRECTORY/compactor
  retention_enabled: true
  delete_request_store: filesystem
analytics:
  reporting_enabled: false
EOF
  if ! loki -verify-config -config.file="$next_file" >/dev/null 2>&1; then
    loki -verify-config -config.file="$next_file" || true
    rm -f "$next_file"
    echo "the new loki.yml does not check: the one in use is kept"
    exit 1
  fi
  install -m 644 "$next_file" "$OPS_DIRECTORY/loki.yml"
  rm -f "$next_file"
}

# Writes Alloy's config: it reads this box's journal and sends every line to this box's Loki and, once the peer is
# trusted, to the peer's. Each Loki has its own reader, so a peer that is down holds back only its own copy: that
# reader waits where it stopped, for up to a day, and catches up when the peer is back.
write_alloy_config() {
  local next_file self_labels
  next_file=$(mktemp)
  self_labels="{box = \"$BOX_NAME\", job = \"journal\"}"
  cat > "$next_file" <<EOF
// Written by infra/ops/ops-box.sh on each run: change the script, not this file.
logging {
  level = "warn"
}

loki.relabel "journal" {
  forward_to = []

  rule {
    source_labels = ["__journal__systemd_unit"]
    target_label  = "unit"
  }

  rule {
    source_labels = ["__journal_priority_keyword"]
    target_label  = "level"
  }

  rule {
    source_labels = ["__journal_syslog_identifier"]
    target_label  = "program"
  }
}

loki.source.journal "to_self" {
  max_age       = "12h"
  relabel_rules = loki.relabel.journal.rules
  labels        = $self_labels
  forward_to    = [loki.write.self.receiver]
}

loki.write "self" {
  endpoint {
    url = "http://$LOKI_ADDRESS/loki/api/v1/push"
  }
}
EOF
  if peer_trusted; then
    cat >> "$next_file" <<EOF

loki.source.journal "to_peer" {
  max_age       = "12h"
  relabel_rules = loki.relabel.journal.rules
  labels        = $self_labels
  forward_to    = [loki.write.peer.receiver]
}

loki.write "peer" {
  endpoint {
    url                 = "https://$PEER_IP:$LOKI_PEER_PORT/loki/api/v1/push"
    max_backoff_retries = 300

    tls_config {
      ca_file   = "$TLS_DIRECTORY/peer-cert.pem"
      cert_file = "$TLS_DIRECTORY/cert.pem"
      key_file  = "$TLS_DIRECTORY/key.pem"
    }
  }
}
EOF
  fi
  if ! alloy fmt "$next_file" >/dev/null 2>&1; then
    alloy fmt "$next_file" || true
    rm -f "$next_file"
    echo "the new alloy config does not check: the one in use is kept"
    exit 1
  fi
  install -m 644 "$next_file" "$OPS_DIRECTORY/alloy.alloy"
  rm -f "$next_file"
}

# Writes Caddy's door for the peer's logs. Only a client that holds the peer's own key gets in, and it may only add
# logs. Until the peer is trusted, there is no door.
write_peer_logs_site() {
  if ! peer_trusted; then
    rm -f "$CADDY_DIRECTORY/dfo-ops/logs.caddy"
    return 0
  fi
  cat > "$CADDY_DIRECTORY/dfo-ops/logs.caddy" <<EOF
# Written by infra/ops/ops-box.sh: the peer's Alloy sends its logs here, and nothing else gets through.
https://:$LOKI_PEER_PORT {
	tls $TLS_DIRECTORY/cert.pem $TLS_DIRECTORY/key.pem {
		client_auth {
			mode require_and_verify
			trust_pool file $TLS_DIRECTORY/peer-cert.pem
		}
	}
	handle /loki/api/v1/push {
		reverse_proxy $LOKI_ADDRESS
	}
	handle {
		respond 404
	}
}
EOF
}

# Writes main.caddy, where Caddy starts: the beta's Caddyfile, then the watch's sites. Where a client certificate is
# asked for, Caddy turns away a request whose TLS name differs from its Host, and a peer that connects by IP always
# differs. The log door has its port to itself, so with that check off there, nothing gets past the certificate.
write_main_caddy() {
  {
    echo "# Caddy starts here, as infra/ops/ops-box.sh sets it. The beta's deploy owns the Caddyfile, the watch dfo-ops/."
    if peer_trusted; then
      printf '{\n\tservers :%s {\n\t\tstrict_sni_host insecure_off\n\t}\n}\n' "$LOKI_PEER_PORT"
    fi
    echo "import $CADDY_DIRECTORY/Caddyfile"
    echo "import $CADDY_DIRECTORY/dfo-ops/*.caddy"
  } > "$CADDY_DIRECTORY/main.caddy"
}

# Checks main.caddy with the environment Caddy itself runs with, since the beta's Caddyfile reads a key from it.
check_caddy_config() {
  local caddy_environment_files caddy_validation environment_file
  caddy_environment_files=$(systemctl show caddy -p EnvironmentFiles | sed -n 's/^EnvironmentFiles=\([^ ]*\).*/\1/p')
  if ! caddy_validation=$(
    set -a
    for environment_file in $caddy_environment_files; do
      # shellcheck source=/dev/null
      if [ -r "$environment_file" ]; then . "$environment_file"; fi
    done
    set +a
    caddy validate --config "$CADDY_DIRECTORY/main.caddy" --adapter caddyfile 2>&1
  ); then
    echo "$caddy_validation" | grep -v health_checker | tail -n 5
    echo "main.caddy does not check: Caddy keeps the config it runs"
    exit 1
  fi
}

# Waits up to the given seconds for an address to answer 200.
wait_for() {
  local address=$1 seconds=$2 attempt
  for attempt in $(seq 1 "$seconds"); do
    [ "$(curl -s -o /dev/null -m 2 -w '%{http_code}' "$address" || true)" = 200 ] && return 0
    sleep 1
  done
  echo "$address did not answer within $seconds s"
  return 1
}

# Prints each target Prometheus scrapes and whether it is up, once each has been scraped at least once. Prometheus
# says it is ready before it has its targets, so an empty list means it is not done yet.
show_targets() {
  local attempt
  for attempt in $(seq 1 30); do
    curl -s "http://$PROMETHEUS_ADDRESS/api/v1/targets" | jq -e '.data.activeTargets | length > 0 and
      ([.[] | select(.health == "unknown")] | length == 0)' >/dev/null && break
    sleep 1
  done
  curl -s "http://$PROMETHEUS_ADDRESS/api/v1/targets" |
    jq -r '.data.activeTargets[] | "\(.health)\t\(.labels.job)\t\(.labels.instance)\t\(.lastError)"' | sort -k2
}

# Prints whether Alertmanager is in a cluster, and with how many members.
show_alertmanager_cluster() {
  curl -s "http://$ALERTMANAGER_ADDRESS/api/v2/status" |
    jq -r '"alertmanager: cluster \(.cluster.status // "off"), \(.cluster.peers // [] | length) members"'
}

if [ "$command_name" = trust ]; then
  [ -f "$BOX_SETTINGS" ] || { echo "run setup on this box first"; exit 1; }
  # shellcheck source=/dev/null
  . "$BOX_SETTINGS"
  peer_certificate=$(mktemp)
  cat > "$peer_certificate"
  openssl x509 -in "$peer_certificate" -noout -subject -ext subjectAltName -enddate ||
    { echo "stdin is not a certificate: nothing changed"; rm -f "$peer_certificate"; exit 1; }
  install -m 644 "$peer_certificate" "$TLS_DIRECTORY/peer-cert.pem"
  rm -f "$peer_certificate"
  write_prometheus_config
  write_alertmanager_service
  write_alloy_config
  write_peer_logs_site
  write_main_caddy
  check_caddy_config
  systemctl daemon-reload
  systemctl restart prometheus prometheus-alertmanager alloy
  systemctl reload caddy
  wait_for "http://$PROMETHEUS_ADDRESS/-/ready" 60
  wait_for "http://$ALERTMANAGER_ADDRESS/-/ready" 60
  show_targets
  show_alertmanager_cluster
  exit 0
fi

# The client secret is typed into the terminal and goes into a root-only file, so it is never in a command line,
# a shell history or a screen. GitHub sign-in stays off until the file exists.
if [ "$command_name" = github ]; then
  [ -f "$BOX_SETTINGS" ] || { echo "run setup on this box first"; exit 1; }
  # shellcheck source=/dev/null
  . "$BOX_SETTINGS"
  [ -t 0 ] || { echo "run it with ssh -t, so it can ask in the terminal"; exit 1; }
  echo "The GitHub OAuth app for https://$PUBLIC_NAME, with the callback URL https://$PUBLIC_NAME/login/github"
  read -r -p "Client ID: " client_id
  read -r -s -p "Client secret (not shown): " client_secret
  echo
  if [[ ! "$client_id" =~ ^[A-Za-z0-9]+$ || ! "$client_secret" =~ ^[A-Za-z0-9]+$ ]]; then
    echo "a client ID and a client secret are letters and digits: nothing changed"
    exit 1
  fi
  # The redirection sits inside the subshell, after its umask, so the file is root's alone from its first byte.
  (
    umask 077
    {
      printf 'GF_AUTH_GITHUB_ENABLED=true\nGF_AUTH_OAUTH_AUTO_LOGIN=true\nGF_AUTH_GITHUB_CLIENT_ID=%s\n' "$client_id"
      printf 'GF_AUTH_GITHUB_CLIENT_SECRET=%s\n' "$client_secret"
    } > "$GITHUB_SETTINGS"
  )
  chown root:root "$GITHUB_SETTINGS"
  chmod 600 "$GITHUB_SETTINGS"
  systemctl restart grafana-server
  wait_for "http://127.0.0.1:$GRAFANA_PORT/api/health" 120
  echo "GitHub sign-in is on: https://$PUBLIC_NAME/ lets in $GITHUB_USERS"
  exit 0
fi

# Anyone who has a webhook's URL can post to its channel, so the URL is typed into the terminal or piped from the
# other box, and kept in a file only root and Alertmanager may read. curl reads it from stdin, not a command line.
if [ "$command_name" = discord ]; then
  [ -f "$BOX_SETTINGS" ] || { echo "run setup on this box first"; exit 1; }
  # shellcheck source=/dev/null
  . "$BOX_SETTINGS"
  webhook_url=''
  if [ -t 0 ]; then
    read -r -s -p "Discord webhook URL (not shown): " webhook_url
    echo
  else
    IFS= read -r webhook_url || [ -n "$webhook_url" ]
  fi
  if [[ ! "$webhook_url" =~ ^https://(discord|discordapp)\.com/api/webhooks/[0-9]+/[A-Za-z0-9_-]+$ ]]; then
    echo "that is not a Discord webhook URL: nothing changed"
    exit 1
  fi
  (umask 077 && printf '%s\n' "$webhook_url" > "$DISCORD_WEBHOOK_FILE")
  chown root:prometheus "$DISCORD_WEBHOOK_FILE"
  chmod 640 "$DISCORD_WEBHOOK_FILE"
  write_alertmanager_config
  systemctl restart prometheus-alertmanager
  wait_for "http://$ALERTMANAGER_ADDRESS/-/ready" 60
  if printf 'url = "%s"\n' "$webhook_url" | curl -fsS -o /dev/null -K - -H 'Content-Type: application/json' \
    --data "{\"content\": \"The watch on $BOX_NAME sends its alerts to this channel.\"}"; then
    echo "alerts from $BOX_NAME go to the webhook's channel: a test message is there now"
  else
    echo "Discord refused the test message: check the webhook, then run this again"
    exit 1
  fi
  exit 0
fi
[ "$command_name" = setup ] || { echo "unknown command: $command_name (setup, trust, github or discord)"; exit 1; }

: "${BOX_NAME:?set BOX_NAME: this box as the dashboards name it, such as game-server}"
: "${PEER_NAME:?set PEER_NAME: the other box as the dashboards name it, such as ci-box}"
: "${PEER_IP:?set PEER_IP: the other box, the only address that may read the metrics of this one}"
: "${PUBLIC_NAME:?set PUBLIC_NAME: the name Grafana is served at, such as watch.daggerfalljs.dev}"
: "${GITHUB_USERS:?set GITHUB_USERS: the GitHub logins that may sign in, with commas between}"
[[ "$PUBLIC_NAME" =~ ^[a-z0-9.-]+$ ]] || { echo "PUBLIC_NAME is not a host name: $PUBLIC_NAME"; exit 1; }
[[ "$GITHUB_USERS" =~ ^[A-Za-z0-9-]+(,[A-Za-z0-9-]+)*$ ]] || { echo "GITHUB_USERS is not logins with commas: $GITHUB_USERS"; exit 1; }
install -d -m 755 "$OPS_DIRECTORY" "$OPS_DIRECTORY/dashboards"
printf 'BOX_NAME=%q\nPEER_NAME=%q\nPEER_IP=%q\nPUBLIC_NAME=%q\nGITHUB_USERS=%q\n' \
  "$BOX_NAME" "$PEER_NAME" "$PEER_IP" "$PUBLIC_NAME" "$GITHUB_USERS" > "$BOX_SETTINGS"

echo "== packages"
install -d -m 755 /etc/apt/keyrings
if [ ! -s /etc/apt/keyrings/grafana.asc ]; then
  curl -fsSL -o /etc/apt/keyrings/grafana.asc https://apt.grafana.com/gpg.key
fi
echo 'deb [signed-by=/etc/apt/keyrings/grafana.asc] https://apt.grafana.com stable main' > /etc/apt/sources.list.d/grafana.list
printf 'Package: %s\nPin: version %s.*\nPin-Priority: 990\n\n' grafana "$GRAFANA_MAJOR" loki "$LOKI_MAJOR" \
  alloy "$ALLOY_MAJOR" > /etc/apt/preferences.d/dfo-ops-grafana
echo 'Unattended-Upgrade::Origins-Pattern { "site=apt.grafana.com"; };' > /etc/apt/apt.conf.d/52dfo-ops-grafana
# Caddy comes from the same source as the game server's own. A Caddy already there is left as it is: an upgrade
# restarts it, and on the game server it carries the beta's players too.
if ! command -v caddy >/dev/null; then
  curl -1sLf https://dl.cloudsmith.io/public/caddy/stable/gpg.key |
    gpg --batch --yes --dearmor -o /usr/share/keyrings/caddy-stable-archive-keyring.gpg
  curl -1sLf https://dl.cloudsmith.io/public/caddy/stable/debian.deb.txt > /etc/apt/sources.list.d/caddy-stable.list
  chmod o+r /usr/share/keyrings/caddy-stable-archive-keyring.gpg /etc/apt/sources.list.d/caddy-stable.list
  apt-get update -qq
  apt-get -y -qq install caddy >/dev/null
fi
apt-get update -qq
# The collectors add each drive's health and wear, and whether the box waits for a reboot. sponge, from moreutils,
# writes their files whole. sqlite3 reads the game's account store for dfo-ops-database.
apt-get -y -qq install --no-install-recommends prometheus prometheus-node-exporter prometheus-blackbox-exporter \
  prometheus-alertmanager prometheus-node-exporter-collectors smartmontools nvme-cli moreutils grafana loki alloy \
  acl jq curl openssl ufw ca-certificates sqlite3 >/dev/null
rm -rf /var/cache/dfo-ops
for package_name in prometheus prometheus-node-exporter prometheus-alertmanager grafana loki alloy caddy; do
  printf '%s %s\n' "$package_name" "$(dpkg-query -W -f '${Version}' "$package_name")"
done | paste -sd ',' | sed 's/,/, /g'

echo "== certificate"
# The peer reads this box's metrics over TLS with this certificate, which it trusts by copy. The same pair lets the
# two Alertmanagers and the two log doors know each other.
if [ ! -s "$TLS_DIRECTORY/cert.pem" ]; then
  install -d -m 755 "$TLS_DIRECTORY"
  openssl req -x509 -newkey ec -pkeyopt ec_paramgen_curve:prime256v1 -nodes -days 3650 -subj "/CN=$(hostname -f)" \
    -addext "subjectAltName=IP:$public_ip,IP:127.0.0.1" -keyout "$TLS_DIRECTORY/key.pem" \
    -out "$TLS_DIRECTORY/cert.pem" 2>/dev/null
fi
chown root:prometheus "$TLS_DIRECTORY/key.pem"
chmod 640 "$TLS_DIRECTORY/key.pem"
chmod 644 "$TLS_DIRECTORY/cert.pem"
# node_exporter and Alertmanager read the key as prometheus. Caddy shows it at the log door, and Alloy at the peer's.
setfacl -m u:caddy:r,u:alloy:r "$TLS_DIRECTORY/key.pem"
openssl x509 -in "$TLS_DIRECTORY/cert.pem" -noout -ext subjectAltName | tail -n 1

echo "== configuration"
printf 'tls_server_config:\n  cert_file: %s\n  key_file: %s\n' "$TLS_DIRECTORY/cert.pem" "$TLS_DIRECTORY/key.pem" \
  > "$OPS_DIRECTORY/node-exporter-web.yml"
install -m 644 "$script_dir/rules.yml" "$OPS_DIRECTORY/rules.yml"
install -m 644 "$script_dir/blackbox.yml" "$OPS_DIRECTORY/blackbox.yml"
install -m 644 "$script_dir"/dashboards/*.json "$OPS_DIRECTORY/dashboards/"
promtool check rules "$OPS_DIRECTORY/rules.yml" | grep -E 'SUCCESS|FAILED'
write_prometheus_config
write_alertmanager_config
# Loki's package makes loki a user without a group of its own.
install -d -m 700 -o loki "$LOKI_DIRECTORY"
write_loki_config
write_alloy_config
grafana_password_file=$OPS_DIRECTORY/grafana-admin-password
if [ ! -s "$grafana_password_file" ]; then
  (umask 077 && openssl rand -hex 16 | tr -d '\n' > "$grafana_password_file")
fi
chown root:root "$grafana_password_file"
chmod 600 "$grafana_password_file"
if [ -f "$GITHUB_SETTINGS" ]; then
  chown root:root "$GITHUB_SETTINGS"
  chmod 600 "$GITHUB_SETTINGS"
fi
if [ -f "$DISCORD_WEBHOOK_FILE" ]; then
  chown root:prometheus "$DISCORD_WEBHOOK_FILE"
  chmod 640 "$DISCORD_WEBHOOK_FILE"
fi
cat > /etc/grafana/provisioning/datasources/dfo-ops.yaml <<EOF
apiVersion: 1
datasources:
  - name: Prometheus
    uid: dfo-prometheus
    type: prometheus
    access: proxy
    url: http://$PROMETHEUS_ADDRESS
    isDefault: true
    editable: false
  - name: Loki
    uid: dfo-loki
    type: loki
    access: proxy
    url: http://$LOKI_ADDRESS
    editable: false
EOF
cat > /etc/grafana/provisioning/dashboards/dfo-ops.yaml <<EOF
apiVersion: 1
providers:
  - name: dfo-ops
    folder: Daggerfall Online
    type: file
    disableDeletion: true
    allowUiUpdates: false
    options:
      path: $OPS_DIRECTORY/dashboards
EOF

echo "== services"
install -m 755 "$script_dir/ops-units.sh" /usr/local/sbin/dfo-ops-units
install -m 755 "$script_dir/ops-database.sh" /usr/local/sbin/dfo-ops-database
install -d -m 755 "$TEXTFILE_DIRECTORY"
# Drop-ins set each service's flags, so the packages' own files stay untouched and upgrade without a question.
install -d /etc/systemd/system/prometheus.service.d /etc/systemd/system/prometheus-node-exporter.service.d \
  /etc/systemd/system/prometheus-blackbox-exporter.service.d /etc/systemd/system/grafana-server.service.d \
  /etc/systemd/system/loki.service.d /etc/systemd/system/alloy.service.d
cat > /etc/systemd/system/prometheus.service.d/dfo-ops.conf <<EOF
[Service]
ExecStart=
ExecStart=/usr/bin/prometheus --config.file=$OPS_DIRECTORY/prometheus.yml --storage.tsdb.path=/var/lib/prometheus/metrics2/ \
  --storage.tsdb.retention.time=$RETENTION_TIME --storage.tsdb.retention.size=$RETENTION_SIZE \
  --web.listen-address=$PROMETHEUS_ADDRESS
EOF
cat > /etc/systemd/system/prometheus-node-exporter.service.d/dfo-ops.conf <<EOF
[Service]
ExecStart=
ExecStart=/usr/bin/prometheus-node-exporter --web.config.file=$OPS_DIRECTORY/node-exporter-web.yml \
  --web.listen-address=:$EXPORTER_PORT --collector.systemd --collector.systemd.enable-restarts-metrics \
  --collector.systemd.enable-start-time-metrics --collector.textfile.directory=$TEXTFILE_DIRECTORY
EOF
cat > /etc/systemd/system/prometheus-blackbox-exporter.service.d/dfo-ops.conf <<EOF
[Service]
ExecStart=
ExecStart=/usr/bin/prometheus-blackbox-exporter --config.file=$OPS_DIRECTORY/blackbox.yml \
  --web.listen-address=$BLACKBOX_ADDRESS
EOF
write_alertmanager_service
cat > /etc/systemd/system/loki.service.d/dfo-ops.conf <<EOF
[Service]
ExecStart=
ExecStart=/usr/bin/loki -config.file=$OPS_DIRECTORY/loki.yml
EOF
cat > /etc/systemd/system/alloy.service.d/dfo-ops.conf <<EOF
[Service]
ExecStart=
ExecStart=/usr/bin/alloy run --disable-reporting --server.http.listen-addr=$ALLOY_ADDRESS \
  --storage.path=/var/lib/alloy/data $OPS_DIRECTORY/alloy.alloy
EOF
# Grafana answers on this box alone, and Caddy serves it at PUBLIC_NAME. Every page needs a sign-in. GitHub vouches for
# who someone is, and only the logins in GITHUB_USERS get a role; Grafana turns away anyone without one. The admin
# login stays as the way in when GitHub is down. Grafana's own metrics page is off, as it would face the world.
github_logins=''
IFS=',' read -r -a github_login_list <<< "$GITHUB_USERS"
for github_login in "${github_login_list[@]}"; do
  github_logins="${github_logins:+$github_logins, }'$github_login'"
done
cat > /etc/systemd/system/grafana-server.service.d/dfo-ops.conf <<EOF
[Service]
EnvironmentFile=-$GITHUB_SETTINGS
Environment=GF_SERVER_HTTP_ADDR=127.0.0.1
Environment=GF_SERVER_HTTP_PORT=$GRAFANA_PORT
Environment=GF_SERVER_DOMAIN=$PUBLIC_NAME
Environment=GF_SERVER_ROOT_URL=https://$PUBLIC_NAME/
Environment=GF_SECURITY_COOKIE_SECURE=true
Environment=GF_AUTH_ANONYMOUS_ENABLED=false
Environment=GF_AUTH_ANONYMOUS_HIDE_VERSION=true
Environment=GF_USERS_ALLOW_SIGN_UP=false
Environment=GF_AUTH_GITHUB_ALLOW_SIGN_UP=true
Environment=GF_AUTH_GITHUB_SCOPES=user:email,read:org
Environment="GF_AUTH_GITHUB_ROLE_ATTRIBUTE_PATH=contains([$github_logins], login) && 'GrafanaAdmin' || ''"
Environment=GF_AUTH_GITHUB_ROLE_ATTRIBUTE_STRICT=true
Environment=GF_AUTH_GITHUB_ALLOW_ASSIGN_GRAFANA_ADMIN=true
Environment=GF_METRICS_ENABLED=false
Environment=GF_ANALYTICS_REPORTING_ENABLED=false
Environment=GF_ANALYTICS_CHECK_FOR_UPDATES=false
Environment=GF_ANALYTICS_CHECK_FOR_PLUGIN_UPDATES=false
Environment=GF_NEWS_NEWS_FEED_ENABLED=false
Environment=GF_DASHBOARDS_DEFAULT_HOME_DASHBOARD_PATH=$OPS_DIRECTORY/dashboards/boxes.json
EOF
cat > /etc/systemd/system/dfo-ops-units.service <<EOF
[Unit]
Description=Daggerfall Online watch: this box's services and listening ports, for node_exporter
After=network-online.target

[Service]
ExecStart=/usr/local/sbin/dfo-ops-units
Restart=always
RestartSec=10
Nice=5
NoNewPrivileges=yes
PrivateTmp=yes
ProtectHome=read-only
ProtectSystem=strict
ReadWritePaths=$TEXTFILE_DIRECTORY

[Install]
WantedBy=multi-user.target
EOF
# It may read the game's state and the backup's copy, and write only its own figures. On a box without the game it
# writes only the time it last ran.
cat > /etc/systemd/system/dfo-ops-database.service <<EOF
[Unit]
Description=Daggerfall Online watch: the game server's databases, for node_exporter
After=network-online.target

[Service]
ExecStart=/usr/local/sbin/dfo-ops-database
Restart=always
RestartSec=10
Nice=10
NoNewPrivileges=yes
PrivateTmp=yes
ProtectHome=read-only
ProtectSystem=strict
ReadWritePaths=$TEXTFILE_DIRECTORY

[Install]
WantedBy=multi-user.target
EOF
watch_services=(dfo-ops-units dfo-ops-database prometheus-node-exporter prometheus-blackbox-exporter prometheus
  prometheus-alertmanager loki alloy grafana-server)
collector_timers=(prometheus-node-exporter-apt.timer prometheus-node-exporter-smartmon.timer
  prometheus-node-exporter-nvme.timer)
systemctl daemon-reload
systemctl enable "${watch_services[@]}" >/dev/null 2>&1
systemctl enable --now "${collector_timers[@]}" >/dev/null 2>&1
# An install starts its service on the package's own config. Alertmanager's fails on a box with no private address,
# and its failed starts would make systemd refuse this restart.
systemctl reset-failed "${watch_services[@]}" 2>/dev/null || true
systemctl restart "${watch_services[@]}"

echo "== caddy"
# The realm's deploy writes the Caddyfile whole. So Caddy starts from main.caddy, which imports the Caddyfile and the
# watch's own sites from dfo-ops/: the deploy needs no change, and cannot drop a site.
install -d -m 755 "$CADDY_DIRECTORY/dfo-ops"
if [ ! -d "$REALM_DIRECTORY" ]; then
  echo '# This box serves the watch alone. Its sites are in dfo-ops/, which main.caddy imports.' > "$CADDY_DIRECTORY/Caddyfile"
fi
cat > "$CADDY_DIRECTORY/dfo-ops/watch.caddy" <<EOF
# Written by infra/ops/ops-box.sh: the watch's Grafana, which asks for its own sign-in.
$PUBLIC_NAME {
	encode zstd gzip
	header Strict-Transport-Security "max-age=31536000"
	reverse_proxy 127.0.0.1:$GRAFANA_PORT
}
EOF
write_peer_logs_site
write_main_caddy
check_caddy_config
install -d /etc/systemd/system/caddy.service.d
caddy_drop_in_next=$(mktemp)
cat > "$caddy_drop_in_next" <<EOF
[Service]
ExecStart=
ExecStart=/usr/bin/caddy run --environ --config $CADDY_DIRECTORY/main.caddy --adapter caddyfile
ExecReload=
ExecReload=/usr/bin/caddy reload --config $CADDY_DIRECTORY/main.caddy --adapter caddyfile --force
EOF
# A new start line needs a restart, which drops every open connection; otherwise a reload keeps them.
if cmp -s "$caddy_drop_in_next" /etc/systemd/system/caddy.service.d/dfo-ops.conf; then
  rm -f "$caddy_drop_in_next"
  systemctl enable caddy >/dev/null 2>&1
  systemctl reload caddy
else
  install -m 644 "$caddy_drop_in_next" /etc/systemd/system/caddy.service.d/dfo-ops.conf
  rm -f "$caddy_drop_in_next"
  systemctl daemon-reload
  systemctl enable caddy >/dev/null 2>&1
  systemctl restart caddy
fi
systemctl is-active caddy

echo "== firewall"
ufw allow from "$PEER_IP" to any port "$EXPORTER_PORT" proto tcp comment 'dfo-ops: the peer reads metrics' >/dev/null
ufw allow from "$PEER_IP" to any port "$ALERTMANAGER_CLUSTER_PORT" proto tcp \
  comment 'dfo-ops: the Alertmanager cluster' >/dev/null
ufw allow from "$PEER_IP" to any port "$LOKI_PEER_PORT" proto tcp comment 'dfo-ops: the peer sends logs' >/dev/null
ufw allow 80/tcp >/dev/null
ufw allow 443/tcp >/dev/null
ufw status | grep -E "^($EXPORTER_PORT|$ALERTMANAGER_CLUSTER_PORT|$LOKI_PEER_PORT|80|443)/tcp " |
  awk 'END { if (NR < 5) exit 1 } 1' || { echo "the firewall is missing a rule"; exit 1; }

echo "== checks"
wait_for "http://$PROMETHEUS_ADDRESS/-/ready" 60
wait_for "http://$ALERTMANAGER_ADDRESS/-/ready" 60
wait_for "http://$ALLOY_ADDRESS/-/ready" 60
# Loki says it is ready about 15 seconds after it starts, once its ingester has joined its ring.
wait_for "http://$LOKI_ADDRESS/ready" 120
wait_for "http://127.0.0.1:$GRAFANA_PORT/api/health" 120
# Grafana makes its admin with the password "admin", whatever its settings say, so the script sets the file's.
if [ "$(curl -s -o /dev/null -w '%{http_code}' -u "admin:$(cat "$grafana_password_file")" \
  "http://127.0.0.1:$GRAFANA_PORT/api/user")" != 200 ]; then
  (cd /usr/share/grafana && runuser -u grafana -- grafana cli --homepath /usr/share/grafana \
    --config /etc/grafana/grafana.ini admin reset-admin-password --password-from-stdin < "$grafana_password_file" >/dev/null)
  [ "$(curl -s -o /dev/null -w '%{http_code}' -u "admin:$(cat "$grafana_password_file")" \
    "http://127.0.0.1:$GRAFANA_PORT/api/user")" = 200 ] || { echo "grafana's admin password could not be set"; exit 1; }
  echo "grafana's admin password set from $grafana_password_file"
fi
systemctl is-active "${watch_services[@]}" | paste -sd ' '
show_targets
show_alertmanager_cluster
if ! peer_trusted; then
  echo "the peer is not trusted yet: pipe its certificate into this script's trust to trade figures, logs and alerts"
fi
echo "this box's certificate, for the peer's trust: $TLS_DIRECTORY/cert.pem"
resolved_ip=$(getent ahostsv4 "$PUBLIC_NAME" | awk 'NR == 1 { print $1 }' || true)
if [ "$resolved_ip" != "$public_ip" ]; then
  echo "$PUBLIC_NAME points to '${resolved_ip:-nothing}': add an A record for $public_ip, then sudo systemctl reload caddy"
elif wait_for "https://$PUBLIC_NAME/api/health" 90; then
  echo "grafana: https://$PUBLIC_NAME/"
fi
[ -s "$GITHUB_SETTINGS" ] || echo "GitHub sign-in is off until: ssh -t ${SUDO_USER:-root}@$public_ip sudo bash ops/ops-box.sh github"
[ -s "$DISCORD_WEBHOOK_FILE" ] ||
  echo "alerts stay on the box until: ssh -t ${SUDO_USER:-root}@$public_ip sudo bash ops/ops-box.sh discord"
echo "grafana's admin password, for /login?disableAutoLogin when GitHub is down: sudo cat $grafana_password_file"
echo "== done"
