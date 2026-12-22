#!/usr/bin/env bash
# The gate: measures, for one Enterprise Linux release, the seven questions of
# docs/gate.md. Every stage runs in its own clean container. A stage that
# fails does not stop the others: the report says what failed, and the script
# ends with an error.
#
#   gate/run.sh 9|10
#
# Needs Docker on Linux x86_64 and network access. Everything it writes goes
# to out/el<release>/.
set -Eeuo pipefail

el="${1:?usage: gate/run.sh 9|10}"
case "$el" in 9 | 10) ;; *) echo "unknown release: $el" >&2; exit 2 ;; esac
root="$(cd "$(dirname "$0")/.." && pwd)"
out="$root/out/el$el"
image="docker.io/library/almalinux:$el"
qemu="$(command -v qemu-x86_64-static || true)"
mkdir -p "$out/report" "$out/log"

stages=()
failed=0

# stage NAME IMAGE SCRIPT [argument] [-- extra docker options]
stage() {
    local name="$1" with="$2" script="$3" argument="${4:-}" start=$SECONDS result=ok
    shift 3
    if [ $# -gt 0 ]; then shift; fi
    echo "::group::$name"
    # shellcheck disable=SC2086  # an empty argument is no argument
    docker run --rm --platform "$platform" -v "$root:/src:ro" -v "$out:/out" "$@" "$with" \
        bash "/src/gate/$script" $argument 2>&1 | tee "$out/log/stage-${script%.sh}${argument:+-$argument}.log" ||
        result="**FAILED**"
    echo "::endgroup::"
    [ "$result" = ok ] || failed=1
    echo "$name: $result"
    stages+=("| $name | $result | $((SECONDS - start)) s |")
}

platform=linux/amd64
docker pull -q "$image"
digest="$(docker image inspect --format '{{join .RepoDigests " "}}' "$image")"

stage "Build and pack" "$image" build.sh
if [ -d "$out/rpm-r1" ]; then
    stage "Clean install, rpmbuild" "$image" install-check.sh rpm-r1
    stage "Clean install, nFPM" "$image" install-check.sh nfpm
    # SYS_PTRACE: to see which file another user's process is running.
    stage "Reload under load" "$image" reload-check.sh "" --cap-add SYS_PTRACE
    stage "Next to Remi" "$image" remi-compare.sh
fi
stage "Libraries" "$image" libraries.sh
stage "SELinux labels" "$image" selinux.sh

# The oldest processor. AlmaLinux 9 runs on v2 as it is; 10 has a variant.
if [ -d "$out/rpm-r1" ] && [ -n "$qemu" ]; then
    old="$image"
    if [ "$el" = 10 ]; then
        old=
        platform=linux/amd64/v2
        for candidate in docker.io/library/almalinux:10 docker.io/almalinux/10-base:10 quay.io/almalinuxorg/10-base:10; do
            docker pull -q --platform "$platform" "$candidate" || continue
            arch="$(docker run --rm --platform "$platform" "$candidate" rpm -q --qf '%{ARCH}' glibc || true)"
            echo "$candidate: $arch"
            if [ "$arch" = x86_64_v2 ]; then
                old="$candidate"
                break
            fi
        done
    fi
    if [ -n "$old" ]; then
        stage "Oldest processor" "$old" cpu.sh "" -v "$qemu:/qemu:ro"
    else
        stages+=("| Oldest processor | **not measured**: no v2 image found | |")
        failed=1
    fi
else
    stages+=("| Oldest processor | not measured | |")
fi

{
    echo "# Gate, AlmaLinux $el"
    echo
    echo "Image: \`$digest\`. Commit: \`$(git -C "$root" rev-parse --short HEAD 2> /dev/null || echo none)\`. Runner: $(nproc) processors, $(awk '/MemTotal/ {printf "%.0f GiB", $2 / 1048576}' /proc/meminfo)."
    echo
    echo "| Stage | Result | Time |"
    echo "| --- | --- | --- |"
    printf '%s\n' "${stages[@]}"
    echo
    find "$out/report" -name '*.md' | sort | xargs cat
} > "$out/gate-el$el.md"
echo "report: $out/gate-el$el.md"
exit "$failed"
