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

describe() { docker image inspect --format '{{join .RepoDigests " "}}' "$1"; }

# The variant of the system for the oldest processors. AlmaLinux 9 runs on
# x86-64-v2 as it is; AlmaLinux 10 has a second build of the system for it.
# It also has to be the one that compiles: the ordinary AlmaLinux 10 marks
# everything linked on it as needing x86-64-v3, whatever the compiler flags.
find_oldest() {
    oldest="$image"
    oldest_platform=linux/amd64
    if [ "$el" = 9 ]; then return; fi
    oldest=
    oldest_platform=linux/amd64/v2
    local candidate arch
    for candidate in docker.io/almalinux/10-base:10 quay.io/almalinuxorg/10-base:10 docker.io/library/almalinux:10; do
        docker pull -q --platform "$oldest_platform" "$candidate" || continue
        arch="$(docker run --rm --platform "$oldest_platform" "$candidate" rpm -q --qf '%{ARCH}' glibc || true)"
        echo "$candidate: $arch"
        if [ "$arch" = x86_64_v2 ]; then
            # A name of its own: pulling the ordinary image again would take
            # the tag away from this one.
            docker tag "$candidate" gate-oldest
            oldest=gate-oldest
            oldest_digest="$(describe "$candidate")"
            return
        fi
    done
}
oldest_digest="the same"
find_oldest
if [ -z "$oldest" ]; then
    echo "no x86-64-v2 image of AlmaLinux $el was found" >&2
    exit 1
fi

platform=linux/amd64
docker pull -q --platform "$platform" "$image"
digest="$(describe "$image")"

# Built on the oldest variant; everything else runs on the ordinary system,
# which is what the servers have.
platform="$oldest_platform"
stage "Build and pack" "$oldest" build.sh
platform=linux/amd64
if [ -d "$out/rpm-r1" ]; then
    stage "Clean install, rpmbuild" "$image" install-check.sh rpm-r1
    stage "Clean install, nFPM" "$image" install-check.sh nfpm
    # SYS_PTRACE: to see which file another user's process is running.
    stage "Reload under load" "$image" reload-check.sh "" --cap-add SYS_PTRACE
    stage "Next to Remi" "$image" remi-compare.sh
fi
stage "Libraries" "$image" libraries.sh
stage "SELinux labels" "$image" selinux.sh
if [ -d "$out/rpm-r1" ] && [ -n "$qemu" ]; then
    platform="$oldest_platform"
    stage "Oldest processor" "$oldest" cpu.sh "" -v "$qemu:/qemu:ro"
else
    stages+=("| Oldest processor | **not measured** | |")
    failed=1
fi

{
    echo "# Gate, AlmaLinux $el"
    echo
    echo "Image: \`$digest\`. Built on: \`$oldest_digest\`. Commit: \`$(git -C "$root" rev-parse --short HEAD 2> /dev/null || echo none)\`. Runner: $(nproc) processors, $(awk '/MemTotal/ {printf "%.0f GiB", $2 / 1048576}' /proc/meminfo)."
    echo
    echo "| Stage | Result | Time |"
    echo "| --- | --- | --- |"
    printf '%s\n' "${stages[@]}"
    echo
    find "$out/report" -name '*.md' | sort | xargs cat
} > "$out/gate-el$el.md"
echo "report: $out/gate-el$el.md"
exit "$failed"
