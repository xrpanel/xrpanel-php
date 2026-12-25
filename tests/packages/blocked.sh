#!/usr/bin/env bash
# A site as the panel runs it: the FPM is the user of the site, without root,
# and the pool has the functions the panel blocks (blocked-functions.txt).
# All extensions are installed, in case one of them opens a way around.
. "$(dirname "$0")/check.sh"

php="$prefix/bin/php"
fpm="$prefix/sbin/php-fpm"
home=/home/site
run=/run/site

dnf -y -q install findutils shadow-utils util-linux > /dev/null 2>&1
mapfile -t files < <(find /packages/ -name '*.rpm' ! -name '*-devel-*')
check "everything installs" dnf -y --setopt=install_weak_deps=False install "${files[@]}"

useradd --create-home --home-dir "$home" --shell /sbin/nologin site
useradd --system --shell /sbin/nologin gateway
useradd --system --shell /sbin/nologin stranger
mkdir -p "$home/public" "$home/tmp" "$run"
cp /tests/site/*.php /tests/blocked-functions.txt "$home/public/"
# What a site would write to get out.
cat > "$home/public/.user.ini" << 'EOF'
user_agent = "from the site"
disable_functions =
enable_dl = On
open_basedir = /
sendmail_path = /bin/true
EOF
chown -R site:site "$home" "$run"
chmod 0711 "$home"

# pool NAME: the second one, without the list, shows that the test sees a
# function that does run.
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
{
    cat << EOF
[global]
pid = $run/fpm.pid
error_log = $run/fpm.log
daemonize = no
process_control_timeout = 10s
EOF
    pool blocked
    echo "php_admin_value[disable_functions] = $(paste -sd, /tests/blocked-functions.txt)"
    pool open
} > /etc/site-fpm.conf

as() {
    local user="$1"
    shift
    setpriv --reuid "$user" --regid "$user" --clear-groups "$@"
}
# ask USER POOL SCRIPT
ask() { as "$1" "$php" /tests/fastcgi.php "$run/$2.sock" "$home/public/$3"; }

check "the FPM accepts what the panel writes" as site "$fpm" -t --fpm-config /etc/site-fpm.conf
as site "$fpm" --nodaemonize --fpm-config /etc/site-fpm.conf > "$run/output" 2>&1 &
for _ in $(seq 1 50); do
    [ -S "$run/open.sock" ] && break
    sleep 0.2
done
check "the FPM is up, and is not root" same "$(id -u site)" \
    "$(awk '$1 == "Uid:" { print $2 }' "/proc/$(cat "$run/fpm.pid")/status")"
check "the web server gets in" same "it ran" "$(ask gateway open exec.php 2>&1)"
check "nobody else does" not ask stranger open exec.php
check "a site cannot do what is blocked" same "end" "$(ask gateway blocked blocked.php 2>&1)"
check "exec() stops the page" not ask gateway blocked exec.php
check "the command line still has it, for Composer" same "it ran" "$("$php" /tests/site/exec.php)"
if [ "$failed" -ne 0 ]; then
    cat "$run/fpm.log" "$run/output"
fi
kill "$(cat "$run/fpm.pid")"
wait
finish
