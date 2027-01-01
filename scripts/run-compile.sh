# shellcheck shell=bash
# What compiles in the build image has in common. Sourced from the directory of
# the repository.

# library_specs WORK SYSTEM [PHP]: the specs of our libraries, all of them or
# only the ones a PHP line uses, and the order they are compiled in.
library_specs() {
    local work="$1" system="$2" library
    shift 2
    cargo run --quiet --locked -- libraries "$@" > "$work/libraries"
    while IFS= read -r library; do
        cargo run --quiet --locked -- library-spec "$library" "$system" > "$work/$library.spec"
    done < "$work/libraries"
}

# outside_specs WORK SYSTEM PHP: the specs of the extensions that do not come
# with PHP, and the order they are compiled in.
outside_specs() {
    local work="$1" system="$2" php="$3" name
    cargo run --quiet --locked -- outside "$php" > "$work/outside"
    while read -r name _; do
        cargo run --quiet --locked -- outside-spec "$name" "$php" "$system" > "$work/outside-$name.spec"
    done < "$work/outside"
}

# run_compile WORK SYSTEM WHAT: the log goes to WORK/build.log.
run_compile() {
    local work="$1" system="$2" what="$3"
    docker run --rm --network=none \
        -v "$PWD/$work:/work:ro" -v "$PWD/out/packages/$system:/packages" \
        -v "$PWD/scripts/compile.sh:/compile.sh:ro" \
        "xrpanel-php-build:$system" bash /compile.sh "$what" > "$work/build.log" 2>&1 && return
    grep -n -m5 -E ' error: |^error: |undefined reference' "$work/build.log" >&2 || true
    tail -n 40 "$work/build.log" >&2
    echo "$what: FAILED ($(grep '^==> ' "$work/build.log" | tail -n 1)), the whole log is in $work/build.log" >&2
    return 1
}

# sizes FILE...
sizes() {
    local file
    for file in "$@"; do
        printf '  %6s KiB  %s\n' "$(($(wc -c < "$file") / 1024))" "${file##*/}"
    done
}
