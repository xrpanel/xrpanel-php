#!/usr/bin/env bash
# The packages are changed under an FPM at work, which is then reloaded with
# SIGUSR2, as the panel does. Eight clients ask for pages from the beginning to
# the end, and every single answer has to be good.
. "$(dirname "$0")/check.sh"
. "$(dirname "$0")/site.sh"

dnf_() { dnf -y --setopt=install_weak_deps=False "$@"; }
# The signal, and the time for the new master to have its socket.
reload() {
    kill -USR2 "$(master)"
    sleep "${1:-1}"
}
state() { ask gateway site state.php 2>&1; }

make_site
mapfile -t first < <(find /packages/ -name '*.rpm' ! -name '*-devel-*')
mapfile -t second < <(find /upgrade/ -name '*.rpm')
check "there is an update for each package" same "${#first[@]}" "${#second[@]}"
check "the packages install" dnf_ install "${first[@]}"
{ global && pool site; } > /etc/site-fpm.conf
start_fpm site
pid="$(master)"
check "the FPM answers" same "as delivered, with soap" "$(state)"

as gateway "$php" /tests/load.php "$run/site.sock" "$home/public/fast.php" "$run/stop" > "$run/load" 2>&1 &
load=$!
sleep 3

echo "-- the update"
check "it installs under the FPM" dnf_ install "${second[@]}"
check "every package is the new one" same "$(rpm -qp "${second[@]}" | sort)" "$(rpm -qa 'xr-*' | sort)"
check "the FPM goes on with the old files" [ -n "$(old_files)" ]
check "and with the old configuration" same "as delivered, with soap" "$(state)"

echo "-- the reload"
ask gateway site slow.php > "$run/slow" 2>&1 &
slow=$!
sleep 1
reload 5
wait "$slow"
check "a page that was being made came to its end" same "it ended" "$(cat "$run/slow")"
check "it is the same process, as the panel expects" same "$pid" "$(master)"
check "with the new files, and no old one" same "" "$(old_files)"
check "and the new configuration" same "updated, with soap" "$(state)"
check "it is still not root" same "$(id -u site)" "$(uid_of "$(master)")"

echo "-- one extension"
check "it is removed under the FPM" dnf_ remove "$package-soap"
check "the FPM still has it" same "updated, with soap" "$(state)"
reload
check "until the reload" same "updated, without soap" "$(state)"
check "it is put back" dnf_ install "$(find /upgrade/ -name "$package-soap-*.rpm")"
reload
check "and is there after the reload" same "updated, with soap" "$(state)"

echo "-- five reloads in a row"
for _ in 1 2 3 4 5; do
    reload
done
check "the FPM is up" same "updated, with soap" "$(state)"

touch "$run/stop"
wait "$load"
sed 's/^/     /' "$run/load"
check "there were enough requests to notice" [ "$(sed -n 's/^good //p' "$run/load")" -gt 2000 ]
check "none was lost" grep -qx "bad 0" "$run/load"
if [ "$failed" -ne 0 ]; then
    tail -n 40 "$run/fpm.log" "$run/output"
fi
kill "$(master)"
wait
finish
