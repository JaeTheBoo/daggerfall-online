#!/bin/bash
# Sets up a box's watch: Prometheus and Grafana, watching this box and its peer, with Grafana served at PUBLIC_NAME
# behind GitHub sign-in. Each box keeps the whole picture, so when one is down the other still shows it. Run it as
# root from a copy of this folder. Safe to run again.
#   setup   (the default) installs and configures it all, from the five names in the line below
#   trust   reads the peer's certificate on stdin, then reads the peer's metrics with it
#   github  asks in the terminal for this box's GitHub OAuth app, then turns sign-in on: run it with ssh -t
#   sudo BOX_NAME=game-server PEER_NAME=ci-box PEER_IP=<ci box> PUBLIC_NAME=watch.<domain> GITHUB_USERS=<login> \
#     bash ops/ops-box.sh
set -euo pipefail
export DEBIAN_FRONTEND=noninteractive
# needrestart would restart services whose libraries an install touched, and a restarted runner loses its job.
export NEEDRESTART_SUSPEND=1

# Grafana faces the world, so it takes Grafana Labs' updates on its own, within this major version.
GRAFANA_MAJOR=13
OPS_DIRECTORY=/etc/dfo-ops
TLS_DIRECTORY=$OPS_DIRECTORY/tls
BOX_SETTINGS=$OPS_DIRECTORY/box.env
GITHUB_SETTINGS=$OPS_DIRECTORY/grafana-github.env
CADDY_DIRECTORY=/etc/caddy
TEXTFILE_DIRECTORY=/var/lib/prometheus/node-exporter
EXPORTER_PORT=9100
PROMETHEUS_ADDRESS=127.0.0.1:9090
BLACKBOX_ADDRESS=127.0.0.1:9115
GRAFANA_PORT=3000
RETENTION_TIME=90d
RETENTION_SIZE=10GB
BETA_DIRECTORY=/srv/dfo/beta
# The beta's public names, as players reach them: "target|service". They follow DNS to whichever box serves them.
PUBLIC_HTTP_PROBES=(
  'https://beta.daggerfalljs.dev/|beta page'
  'https://beta-relay.daggerfalljs.dev/health|beta relay'
  'https://beta-accounts.daggerfalljs.dev/v1/health|beta accounts'
)
PUBLIC_TLS_PROBES=('beta-gs.daggerfalljs.dev:443|beta game server')

[ "$(id -u)" = 0 ] || { echo "run it as root"; exit 1; }
command_name=${1:-setup}
script_dir=$(dirname "$(readlink -f "$0")")

# Prints the probes of the beta's services on this box, read on the box itself: each relay process, the account
# service and the game server. A box without the beta prints none.
local_http_probes() {
  [ -f "$BETA_DIRECTORY/relay.conf" ] || return 0
  local relay_processes process_number
  relay_processes=$(sed -n 's/^RELAY_PROCS=//p' "$BETA_DIRECTORY/relay.conf")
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
scrape_configs:
  - job_name: prometheus
    static_configs:
      - targets: ['$PROMETHEUS_ADDRESS']
        labels: {box: '$BOX_NAME'}
  - job_name: node-self
    scheme: https
    tls_config: {ca_file: '$TLS_DIRECTORY/cert.pem'}
    static_configs:
      - targets: ['127.0.0.1:$EXPORTER_PORT']
        labels: {box: '$BOX_NAME'}
EOF
    if [ -s "$TLS_DIRECTORY/peer-cert.pem" ]; then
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
  systemctl restart prometheus
  wait_for "http://$PROMETHEUS_ADDRESS/-/ready" 60
  show_targets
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
[ "$command_name" = setup ] || { echo "unknown command: $command_name (setup, trust or github)"; exit 1; }

: "${BOX_NAME:?set BOX_NAME: this box as the dashboards name it, such as game-server}"
: "${PEER_NAME:?set PEER_NAME: the other box as the dashboards name it, such as ci-box}"
: "${PEER_IP:?set PEER_IP: the other box, the only address that may read the metrics of this one}"
: "${PUBLIC_NAME:?set PUBLIC_NAME: the name Grafana is served at, such as watch.daggerfalljs.dev}"
: "${GITHUB_USERS:?set GITHUB_USERS: the GitHub logins that may sign in, with commas between}"
[[ "$PUBLIC_NAME" =~ ^[a-z0-9.-]+$ ]] || { echo "PUBLIC_NAME is not a host name: $PUBLIC_NAME"; exit 1; }
[[ "$GITHUB_USERS" =~ ^[A-Za-z0-9-]+(,[A-Za-z0-9-]+)*$ ]] || { echo "GITHUB_USERS is not logins with commas: $GITHUB_USERS"; exit 1; }
public_ip=$(ip -4 route get 1.1.1.1 | awk '{ for (i = 1; i < NF; i++) if ($i == "src") print $(i + 1) }')
install -d -m 755 "$OPS_DIRECTORY" "$OPS_DIRECTORY/dashboards"
printf 'BOX_NAME=%q\nPEER_NAME=%q\nPEER_IP=%q\nPUBLIC_NAME=%q\nGITHUB_USERS=%q\n' \
  "$BOX_NAME" "$PEER_NAME" "$PEER_IP" "$PUBLIC_NAME" "$GITHUB_USERS" > "$BOX_SETTINGS"

echo "== packages"
install -d -m 755 /etc/apt/keyrings
if [ ! -s /etc/apt/keyrings/grafana.asc ]; then
  curl -fsSL -o /etc/apt/keyrings/grafana.asc https://apt.grafana.com/gpg.key
fi
echo 'deb [signed-by=/etc/apt/keyrings/grafana.asc] https://apt.grafana.com stable main' > /etc/apt/sources.list.d/grafana.list
printf 'Package: grafana\nPin: version %s.*\nPin-Priority: 990\n' "$GRAFANA_MAJOR" > /etc/apt/preferences.d/dfo-ops-grafana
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
apt-get -y -qq install --no-install-recommends prometheus prometheus-node-exporter prometheus-blackbox-exporter \
  grafana jq curl openssl ufw ca-certificates >/dev/null
rm -rf /var/cache/dfo-ops
echo "prometheus $(dpkg-query -W -f '${Version}' prometheus), node exporter $(dpkg-query -W -f '${Version}' \
  prometheus-node-exporter), grafana $(dpkg-query -W -f '${Version}' grafana), caddy $(dpkg-query -W -f '${Version}' caddy)"

echo "== certificate"
# The peer reads this box's metrics over TLS with this certificate, which it trusts by copy, as the backups do.
if [ ! -s "$TLS_DIRECTORY/cert.pem" ]; then
  install -d -m 755 "$TLS_DIRECTORY"
  openssl req -x509 -newkey ec -pkeyopt ec_paramgen_curve:prime256v1 -nodes -days 3650 -subj "/CN=$(hostname -f)" \
    -addext "subjectAltName=IP:$public_ip,IP:127.0.0.1" -keyout "$TLS_DIRECTORY/key.pem" \
    -out "$TLS_DIRECTORY/cert.pem" 2>/dev/null
fi
chown root:prometheus "$TLS_DIRECTORY/key.pem"
chmod 640 "$TLS_DIRECTORY/key.pem"
chmod 644 "$TLS_DIRECTORY/cert.pem"
openssl x509 -in "$TLS_DIRECTORY/cert.pem" -noout -ext subjectAltName | tail -n 1

echo "== configuration"
printf 'tls_server_config:\n  cert_file: %s\n  key_file: %s\n' "$TLS_DIRECTORY/cert.pem" "$TLS_DIRECTORY/key.pem" \
  > "$OPS_DIRECTORY/node-exporter-web.yml"
install -m 644 "$script_dir/rules.yml" "$OPS_DIRECTORY/rules.yml"
install -m 644 "$script_dir/blackbox.yml" "$OPS_DIRECTORY/blackbox.yml"
install -m 644 "$script_dir"/dashboards/*.json "$OPS_DIRECTORY/dashboards/"
promtool check rules "$OPS_DIRECTORY/rules.yml" | grep -E 'SUCCESS|FAILED'
write_prometheus_config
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
install -d -m 755 "$TEXTFILE_DIRECTORY"
# Drop-ins set each service's flags, so the packages' own files stay untouched and upgrade without a question.
install -d /etc/systemd/system/prometheus.service.d /etc/systemd/system/prometheus-node-exporter.service.d \
  /etc/systemd/system/prometheus-blackbox-exporter.service.d /etc/systemd/system/grafana-server.service.d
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
watch_services=(dfo-ops-units prometheus-node-exporter prometheus-blackbox-exporter prometheus grafana-server)
systemctl daemon-reload
systemctl enable "${watch_services[@]}" >/dev/null 2>&1
systemctl restart "${watch_services[@]}"

echo "== caddy"
# The beta's deploy writes the Caddyfile whole. So Caddy starts from main.caddy, which imports the Caddyfile and the
# watch's own site from dfo-ops/: the deploy needs no change, and cannot drop the site.
install -d -m 755 "$CADDY_DIRECTORY/dfo-ops"
if [ ! -d "$BETA_DIRECTORY" ]; then
  echo '# This box serves the watch alone. Its site is in dfo-ops/, which main.caddy imports.' > "$CADDY_DIRECTORY/Caddyfile"
fi
cat > "$CADDY_DIRECTORY/dfo-ops/watch.caddy" <<EOF
# Written by infra/ops/ops-box.sh: the watch's Grafana, which asks for its own sign-in.
$PUBLIC_NAME {
	encode zstd gzip
	header Strict-Transport-Security "max-age=31536000"
	reverse_proxy 127.0.0.1:$GRAFANA_PORT
}
EOF
cat > "$CADDY_DIRECTORY/main.caddy" <<EOF
# Caddy starts here, as infra/ops/ops-box.sh sets it. The beta's deploy owns the Caddyfile; the watch owns dfo-ops/.
import $CADDY_DIRECTORY/Caddyfile
import $CADDY_DIRECTORY/dfo-ops/*.caddy
EOF
# Checked with the environment Caddy itself runs with, since the beta's Caddyfile reads a key from it.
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
ufw allow 80/tcp >/dev/null
ufw allow 443/tcp >/dev/null
ufw status | grep -E "^($EXPORTER_PORT|80|443)/tcp " || { echo "the firewall is missing a rule"; exit 1; }

echo "== checks"
wait_for "http://$PROMETHEUS_ADDRESS/-/ready" 60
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
[ -s "$TLS_DIRECTORY/peer-cert.pem" ] || echo "the peer is not trusted yet: pipe its certificate into this script's trust"
echo "this box's certificate, for the peer's trust: $TLS_DIRECTORY/cert.pem"
resolved_ip=$(getent ahostsv4 "$PUBLIC_NAME" | awk 'NR == 1 { print $1 }' || true)
if [ "$resolved_ip" != "$public_ip" ]; then
  echo "$PUBLIC_NAME points to '${resolved_ip:-nothing}': add an A record for $public_ip, then sudo systemctl reload caddy"
elif wait_for "https://$PUBLIC_NAME/api/health" 90; then
  echo "grafana: https://$PUBLIC_NAME/"
fi
[ -s "$GITHUB_SETTINGS" ] || echo "GitHub sign-in is off until: ssh -t ${SUDO_USER:-root}@$public_ip sudo bash ops/ops-box.sh github"
echo "grafana's admin password, for /login?disableAutoLogin when GitHub is down: sudo cat $grafana_password_file"
echo "== done"
