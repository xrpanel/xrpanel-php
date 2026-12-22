#!/usr/bin/env bash
# Item 5: runs the packages on an emulated processor that stops at x86-64-v2.
# Needs a container of the v2 variant of the system: the C library of the
# ordinary AlmaLinux 10 already refuses such a processor.
set -Eeuo pipefail
cd "$(dirname "$0")"
. ./env.sh

report=/out/report/50-cpu.md
# Nehalem is the processor that defines the level: SSE4.2, no AVX.
emulate() { /qemu -cpu Nehalem "$@"; }

{
    echo "## 5. Oldest processor"
    echo
    echo "Emulated with $(/qemu --version | head -1), processor Nehalem. Packages of this image: $(rpm -q --qf '%{ARCH}' glibc)."
    echo
} > "$report"

# Bash, and not /usr/bin/true: in the minimal image that one is a text file.
if ! emulate /usr/bin/bash -c 'exit 0' > /tmp/control 2>&1; then
    {
        echo "**Not measured**: the system itself does not run on this processor. $(tr '\n' ' ' < /tmp/control)"
        echo
    } >> "$report"
    exit 1
fi

if emulate /out/avx-control > /dev/null 2>&1; then
    echo "**FAILED**: the emulated processor accepts AVX2, so this test proves nothing." >> "$report"
    exit 1
fi

script_tools
dnf -y --setopt=install_weak_deps=False install /out/rpm-r1/*.rpm > /out/log/cpu-install.log 2>&1 || {
    echo "**The packages do not install on this variant**: $(grep -m3 -i 'error\|nothing provides' /out/log/cpu-install.log | tr '\n' ' ')" >> "$report"
    exit 1
}

# shellcheck disable=SC2016  # PHP variables, not shell ones
work='
$text = str_repeat("The quick brown fox áéí ", 2000);
$ok = base64_decode(base64_encode($text)) === $text
    && strlen(addslashes($text)) > 0
    && mb_strtoupper($text) !== ""
    && preg_match_all("/fox/u", $text) === 2000
    && password_verify("x", password_hash("x", PASSWORD_BCRYPT, ["cost" => 4]))
    && sodium_crypto_secretbox_open(sodium_crypto_secretbox("m", str_repeat("n", 24), str_repeat("k", 32)), str_repeat("n", 24), str_repeat("k", 32)) === "m"
    && strlen(hash("sha256", $text)) === 64
    && bcadd("1", "2") === "3"
    && gzuncompress(gzcompress($text)) === $text;
$image = imagecreatetruecolor(64, 64);
ob_start(); imagewebp($image); imagepng($image); imagejpeg($image); $ok = $ok && ob_get_length() > 0; ob_end_clean();
$sum = 0; for ($i = 0; $i < 300000; $i++) { $sum += $i % 7; }
$ok = $ok && (new NumberFormatter("pt_BR", NumberFormatter::DECIMAL))->format(1.5) === "1,5";
echo $ok ? "ok" : "wrong", " ", count(get_loaded_extensions()), " extensions\n";
exit($ok ? 0 : 1);'

failed=0
{
    echo "| Check | Result |"
    echo "| --- | --- |"
    echo "| Control: a program with AVX2 is refused | ok |"
    for mode in "opcache.jit=off" "opcache.jit=tracing"; do
        if result="$(emulate "$PREFIX/bin/php" -d opcache.enable_cli=1 -d opcache.jit_buffer_size=16M -d "$mode" -r "$work" 2>&1)"; then
            echo "| Work with every kind of extension, \`$mode\` | $result |"
        else
            echo "| Work with every kind of extension, \`$mode\` | **FAILED** $(echo "$result" | tail -3 | tr '\n|' '  ') |"
            failed=1
        fi
    done
    echo "| \`php-fpm -v\` | $(emulate "$PREFIX/sbin/php-fpm" -v 2>&1 | head -1) |"
    echo
} >> "$report" || failed=1
if grep -q FAILED "$report"; then failed=1; fi

# Which part needs a newer processor: the program alone, then one module at a time.
if [ "$failed" = 1 ]; then
    try() { if emulate "$PREFIX/bin/php" -n "$@" -r 'echo 1;' > /tmp/try 2>&1; then echo ok; else echo "exit $?: $(tail -1 /tmp/try | tr '|' ' ')"; fi; }
    {
        echo "| Alone | Result |"
        echo "| --- | --- |"
        echo "| \`php -n\` | $(try) |"
        for ini in "$PREFIX"/etc/php.d/*.ini; do
            module="$(basename "$ini" .ini)"
            case "$(cat "$ini")" in
                zend_*) echo "| $module | $(try -d "zend_extension=${module#*-}") |" ;;
                *) echo "| $module | $(try -d extension=mysqlnd -d extension=pdo -d extension=dom -d "extension=${module#*-}") |" ;;
            esac
        done
        echo
    } >> "$report"
fi
exit "$failed"
