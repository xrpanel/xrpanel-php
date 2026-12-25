#!/usr/bin/env bash
# What a site may not do. The pool has the functions the panel blocks
# (blocked-functions.txt), and all extensions are installed, in case one of
# them opens a way around.
. "$(dirname "$0")/check.sh"
. "$(dirname "$0")/site.sh"

make_site
mapfile -t files < <(find /packages/ -name '*.rpm' ! -name '*-devel-*')
check "everything installs" dnf -y --setopt=install_weak_deps=False install "${files[@]}"

# What a site would write to get out.
cat > "$home/public/.user.ini" << 'EOF'
user_agent = "from the site"
disable_functions =
enable_dl = On
open_basedir = /
sendmail_path = /bin/true
EOF
{ global && pool site; } > /etc/site-fpm.conf
start_fpm site
check "the FPM is up, and is not root" same "$(id -u site)" "$(uid_of "$(master)")"
check "the web server gets in" same "it ran" "$(ask gateway site exec.php 2>&1)"
check "nobody else does" not ask stranger site exec.php
# Without the list exec() runs: this is how we know that the test would see it,
# and that the block comes from the pool. The page is now in the memory of
# opcache, as the pages of a site are when somebody changes the list.
check "the page is in opcache" same "cached" "$(ask gateway site cached.php 2>&1)"

echo "php_admin_value[disable_functions] = $(paste -sd, /tests/blocked-functions.txt)" >> /etc/site-fpm.conf
check "the FPM accepts what the panel writes" as site "$fpm" -t --fpm-config /etc/site-fpm.conf
reload 1
check "after the reload, the same page stops" not ask gateway site exec.php
check "and stops again" not ask gateway site exec.php
check "a site cannot do what is blocked" same "end" "$(ask gateway site blocked.php 2>&1)"
check "the command line still has it, for Composer" same "it ran" "$("$php" /tests/site/exec.php)"
if [ "$failed" -ne 0 ]; then
    cat "$run/fpm.log" "$run/output"
fi
kill "$(master)"
wait
finish
