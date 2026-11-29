#!/bin/bash
# Writes this box's services and listening ports for node_exporter's textfile collector, every INTERVAL_SECONDS.
# node_exporter knows a service's state, but not what it costs or which ports it holds. ops-box.sh installs this as
# /usr/local/sbin/dfo-ops-units and runs it as dfo-ops-units.service. It runs as root, since only root may see which
# process owns another user's socket.
#   dfo-ops-units          writes the file again and again
#   dfo-ops-units --once   writes it once and prints it
set -uo pipefail
OUTPUT_DIRECTORY=${OUTPUT_DIRECTORY:-/var/lib/prometheus/node-exporter}
OUTPUT_FILE=$OUTPUT_DIRECTORY/dfo_units.prom
INTERVAL_SECONDS=${INTERVAL_SECONDS:-15}
# The services the dashboards show, as systemctl patterns: the game's, the CI runners, and the watch itself.
UNIT_PATTERNS=('dfo-*' 'actions.runner.*' 'caddy.service' 'prometheus*' 'grafana-server.service' 'loki.service'
  'alloy.service' 'fail2ban.service')

# Prints a label value with its backslashes and double quotes escaped, as the text format asks.
escape_label() {
  local value=$1
  value=${value//\\/\\\\}
  printf '%s' "${value//\"/\\\"}"
}

# Prints the service that owns a process, from its control group: the last part of the path.
unit_of_process() {
  local process_id=$1 control_group
  control_group=$(sed -n 's/^0:://p' "/proc/$process_id/cgroup" 2>/dev/null)
  printf '%s' "${control_group##*/}"
}

write_units() {
  local unit_names
  mapfile -t unit_names < <(systemctl list-units --all --type=service --output=json "${UNIT_PATTERNS[@]}" |
    jq -r '.[].unit')
  [ "${#unit_names[@]}" -gt 0 ] || return 0
  # systemctl show prints one block a service, its properties as key=value lines and a blank line after. The text
  # format wants each metric's lines together, so each metric gathers its lines and all are printed at the end.
  systemctl show "${unit_names[@]}" --property=Id,ActiveState,UnitFileState,Type,NRestarts,CPUUsageNSec,MemoryCurrent |
    awk -F= '
      # A unit name may hold a backslash, from systemd escaping a path, but never a double quote.
      function escape(value) { gsub(/\\/, "&&", value); return value }
      # systemd says "[not set]" or the largest 64-bit number when it does not account for a value.
      function measured(value) { return value ~ /^[0-9]+$/ && value != "18446744073709551615" }
      function flush() {
        if (id == "") return
        unit = "unit=\"" escape(id) "\""
        info_lines = info_lines sprintf("dfo_unit_info{%s,enabled=\"%s\",kind=\"%s\"} 1\n", unit, escape(enabled), escape(kind))
        active_lines = active_lines sprintf("dfo_unit_active{%s} %d\n", unit, (active == "active" || active == "reloading"))
        if (measured(cpu)) cpu_lines = cpu_lines sprintf("dfo_unit_cpu_seconds_total{%s} %.3f\n", unit, cpu / 1e9)
        if (measured(memory)) memory_lines = memory_lines sprintf("dfo_unit_memory_bytes{%s} %s\n", unit, memory)
        if (measured(restarts)) restart_lines = restart_lines sprintf("dfo_unit_restarts_total{%s} %s\n", unit, restarts)
        id = ""; active = ""; enabled = ""; kind = ""; cpu = ""; memory = ""; restarts = ""
      }
      function family(name, kind_of_metric, help, lines) {
        printf "# HELP %s %s\n# TYPE %s %s\n%s", name, help, name, kind_of_metric, lines
      }
      $0 == "" { flush(); next }
      $1 == "Id" { id = $2 }
      $1 == "ActiveState" { active = $2 }
      $1 == "UnitFileState" { enabled = $2 }
      $1 == "Type" { kind = $2 }
      $1 == "NRestarts" { restarts = $2 }
      $1 == "CPUUsageNSec" { cpu = $2 }
      $1 == "MemoryCurrent" { memory = $2 }
      END {
        flush()
        family("dfo_unit_info", "gauge", "A watched service: whether it starts at boot, and its kind (oneshot runs and ends).", info_lines)
        family("dfo_unit_active", "gauge", "Whether the service is running (1) or not (0).", active_lines)
        family("dfo_unit_cpu_seconds_total", "counter", "CPU time the service has used since it started.", cpu_lines)
        family("dfo_unit_memory_bytes", "gauge", "Memory the service holds now.", memory_lines)
        family("dfo_unit_restarts_total", "counter", "Times systemd restarted the service by itself.", restart_lines)
      }
    '
}

write_listening_ports() {
  echo '# HELP dfo_listening A listening socket, with the program and the service that own it.'
  echo '# TYPE dfo_listening gauge'
  local protocol state receive_queue send_queue local_address peer_address owners
  local address port program process_id
  # Each line: protocol, state, queues, local address, peer address, then users:(("program",pid=N,fd=N),...).
  while read -r protocol state receive_queue send_queue local_address peer_address owners; do
    port=${local_address##*:}
    address=${local_address%:*}
    program=$(sed -n 's/^users:(("\([^"]*\)".*/\1/p' <<< "$owners")
    process_id=$(sed -n 's/^users:(("[^"]*",pid=\([0-9]*\).*/\1/p' <<< "$owners")
    printf 'dfo_listening{protocol="%s",address="%s",port="%s",program="%s",unit="%s"} 1\n' \
      "$protocol" "$(escape_label "$address")" "$port" "$(escape_label "$program")" \
      "$(escape_label "$([ -n "$process_id" ] && unit_of_process "$process_id")")"
  done < <(ss -H -l -n -p -t -u) | sort -u
}

write_once() {
  local next_file
  next_file=$(mktemp "$OUTPUT_FILE.XXXXXX")
  {
    write_units
    write_listening_ports
    echo '# HELP dfo_units_written_seconds When this file was last written, so a stalled writer shows.'
    echo '# TYPE dfo_units_written_seconds gauge'
    echo "dfo_units_written_seconds $(date +%s)"
  } > "$next_file"
  chmod 644 "$next_file"
  # node_exporter reads only *.prom, and a rename is whole, so it never reads half a file.
  mv "$next_file" "$OUTPUT_FILE"
}

mkdir -p "$OUTPUT_DIRECTORY"
if [ "${1:-}" = --once ]; then
  write_once
  cat "$OUTPUT_FILE"
  exit 0
fi
while true; do
  write_once || echo "could not write $OUTPUT_FILE"
  sleep "$INTERVAL_SECONDS"
done
