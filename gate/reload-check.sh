#!/usr/bin/env bash
# Item 6: replaces the packages under a running FPM and reloads it with
# SIGUSR2, while clients keep asking for pages. The FPM runs the way the
# panel runs it: a master without root, `ondemand`, a unix socket whose ACL
# lets the web server in, and process_control_timeout set.
set -Eeuo pipefail
cd "$(dirname "$0")"
. ./env.sh

report=/out/report/60-reload.md
mkdir -p /out/report /out/log
if [ -z "${GATE_LOCAL:-}" ]; then
    script_tools
    dnf -y -q install nginx procps-ng util-linux shadow-utils "/out/rpm-r1"/*.rpm > /out/log/reload-install.log 2>&1
fi

site=/srv/gate
run=/run/gate

# Whatever happens, the logs come out, and a stop halfway is said in the report.
finish() {
    local code=$?
    # The FPM creates its log for root only; the runner has to read the copy.
    install -m 0644 "$run/fpm.log" /out/log/reload-fpm.log 2> /dev/null || true
    install -m 0644 "$run/nginx.log" /out/log/reload-nginx.log 2> /dev/null || true
    if [ ! -s "$report" ]; then
        printf '## 6. SIGUSR2 after the package is replaced\n\n**Not measured**: stopped at line %s.\n\n' "$stopped" > "$report"
    fi
    exit "$code"
}
stopped=unknown
trap 'stopped=$LINENO' ERR
trap finish EXIT
useradd --system --home-dir "$site" --shell /sbin/nologin gatesite
web="$(id -un nginx 2> /dev/null || id -un www-data)"
mkdir -p "$site" "$run"
chmod 0755 "$run" "$site"
chown gatesite "$run"
echo '<?php usleep(20000); echo PHP_VERSION, " ", getmypid();' > "$site/fast.php"
echo '<?php sleep(3); echo "slow";' > "$site/slow.php"
echo '<?php echo json_encode(opcache_get_status(false)["opcache_enabled"] ?? false);' > "$site/opcache.php"

cat > "$run/fpm.conf" << EOF
[global]
pid = $run/fpm.pid
error_log = $run/fpm.log
daemonize = no
process_control_timeout = 10s
[gate]
listen = $run/gate.sock
listen.mode = 0660
listen.acl_users = $web
pm = ondemand
pm.max_children = 10
pm.process_idle_timeout = 10s
security.limit_extensions = .php
EOF
cat > "$run/nginx.conf" << EOF
user $web;
worker_processes 1;
pid $run/nginx.pid;
error_log $run/nginx.log;
events { worker_connections 256; }
http {
    access_log off;
    server {
        listen 127.0.0.1:8099;
        root $site;
        location ~ \.php\$ {
            fastcgi_pass unix:$run/gate.sock;
            fastcgi_param SCRIPT_FILENAME \$document_root\$fastcgi_script_name;
            fastcgi_param REQUEST_METHOD \$request_method;
            fastcgi_param QUERY_STRING \$query_string;
        }
    }
}
EOF

setpriv --reuid gatesite --regid gatesite --clear-groups \
    "$PREFIX/sbin/php-fpm" --nodaemonize --fpm-config "$run/fpm.conf" &
for _ in $(seq 50); do
    if [ -S "$run/gate.sock" ] && [ -s "$run/fpm.pid" ]; then break; fi
    sleep 0.1
done
master="$(cat "$run/fpm.pid")"
nginx -c "$run/nginx.conf"

ask() { curl -s -o /dev/null -w '%{http_code}\n' --max-time 20 "http://127.0.0.1:8099/$1"; }
client() { while [ ! -e "$run/stop" ]; do ask fast.php || true; done > "$run/codes.$1"; }
binary() { readlink "/proc/$master/exe"; }
reload() { kill -USR2 "$master"; sleep "${1:-2}"; }

owner="$(stat -c %U "/proc/$master")"
opcache="$(curl -s http://127.0.0.1:8099/opcache.php)"
clients=()
for n in 1 2 3 4 5 6 7 8; do
    client "$n" &
    clients+=($!)
done
sleep 2

if [ -z "${GATE_LOCAL:-}" ]; then
    dnf -y -q install /out/rpm-r2/*.rpm > /out/log/reload-upgrade.log 2>&1
else
    # Same effect as an upgrade: a new file takes the name.
    cp "$PREFIX/sbin/php-fpm" "$PREFIX/sbin/php-fpm.new"
    mv "$PREFIX/sbin/php-fpm.new" "$PREFIX/sbin/php-fpm"
fi
after_upgrade="$(binary)"
sleep 2

# A request that is already running when the signal arrives.
ask slow.php > "$run/slow" &
slow=$!
sleep 1
reload 4
after_reload="$(binary)"
wait "$slow" || true

for _ in 1 2 3 4 5; do reload 2; done
touch "$run/stop"
wait "${clients[@]}" || true

alive=no
if kill -0 "$master" 2> /dev/null; then alive=yes; fi
total="$(cat "$run"/codes.* | wc -l)"
bad="$(cat "$run"/codes.* | grep -vcx 200 || true)"
{
    echo "## 6. SIGUSR2 after the package is replaced"
    echo
    echo "| What | Result |"
    echo "| --- | --- |"
    echo "| The master runs as | $owner |"
    echo "| OPcache in the FPM | $opcache |"
    echo "| Installed release after the upgrade | $(rpm -q "$PKG" | tail -1) |"
    echo "| Binary of the master after the upgrade | \`$after_upgrade\` |"
    echo "| Binary of the master after SIGUSR2 | \`$after_reload\` |"
    echo "| Same master process, still alive | $alive |"
    echo "| Request of 3 s that was running during the reload | $(cat "$run/slow") |"
    echo "| Requests during the upgrade and six reloads | $total |"
    echo "| Answers other than 200 | $bad ($(cat "$run"/codes.* | sort | uniq -c | awk '{printf "%s×%s ", $1, $2}')) |"
    echo
} > "$report"
nginx -c "$run/nginx.conf" -s stop || true
kill "$master" || true

if [ "$bad" != 0 ] || [ "$alive" != yes ] || [ "$(cat "$run/slow")" != 200 ]; then exit 1; fi
case "$after_reload" in *deleted*) exit 1 ;; esac
