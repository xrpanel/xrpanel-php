# shellcheck shell=bash
# shellcheck disable=SC2154  # prefix comes from check.sh
# A site as the panel runs it, for the tests that need an FPM at work: the
# FPM is the user of the site, without root, and only the web server gets in.

php="$prefix/bin/php"
fpm="$prefix/sbin/php-fpm"
home=/home/site
run=/run/site

# The users, the home and the pages of tests/packages/site/.
make_site() {
    dnf -y -q install findutils gawk shadow-utils util-linux > /dev/null 2>&1
    useradd --create-home --home-dir "$home" --shell /sbin/nologin site
    useradd --system --shell /sbin/nologin gateway
    useradd --system --shell /sbin/nologin stranger
    mkdir -p "$home/public" "$home/tmp" "$run"
    cp /tests/site/*.php /tests/blocked-functions.txt "$home/public/"
    # opcache leaves alone a file of the last two seconds. Those of a site are
    # older, and it has to be at work here too.
    find "$home/public" -type f -exec touch -d '1 hour ago' {} +
    chown -R site:site "$home" "$run"
    chmod 0711 "$home"
}

# What comes before the pools in the configuration. Each FPM that runs at the
# same time has a name.
name=fpm
global() {
    cat << EOF
[global]
pid = $run/$name.pid
error_log = $run/$name.log
daemonize = no
process_control_timeout = 10s
EOF
}

# pool NAME
pool() {
    cat << EOF
[$1]
listen = $run/$1.sock
listen.mode = 0660
listen.acl_users = gateway
pm = ondemand
pm.max_children = 5
pm.process_idle_timeout = 10s
request_terminate_timeout = 30s
security.limit_extensions = .php
php_admin_value[open_basedir] = $home/
php_admin_value[upload_tmp_dir] = $home/tmp
php_admin_value[session.save_path] = $home/tmp
php_admin_value[sendmail_path] = /bin/false
EOF
}

# as USER COMMAND...
as() {
    local user="$1"
    shift
    setpriv --reuid "$user" --regid "$user" --clear-groups "$@"
}

# start_fpm POOL: starts the FPM with its configuration, and waits for the
# socket of the pool.
start_fpm() {
    as site "$fpm" --nodaemonize --fpm-config "/etc/site-$name.conf" >> "$run/output" 2>&1 &
    for _ in $(seq 1 50); do
        [ -S "$run/$1.sock" ] && return
        sleep 0.2
    done
    echo "the FPM did not start" >&2
}

master() { cat "$run/$name.pid"; }
# reload SECONDS: the signal, and the time for the new one to be up.
reload() {
    kill -USR2 "$(master)"
    sleep "$1"
}
uid_of() { awk '$1 == "Uid:" { print $2 }' "/proc/$1/status"; }
# ask USER POOL PAGE
ask() { as "$1" "$php" /tests/fastcgi.php "$run/$2.sock" "$home/public/$3"; }
# Our files the FPM has in memory and that are no longer on the disk. The user
# may read this of its own program, without any privilege.
old_files() { as site sed -n 's#^.* \(/opt/xrpanel/.*\) (deleted)$#\1#p' "/proc/$(master)/maps" | sort -u; }
