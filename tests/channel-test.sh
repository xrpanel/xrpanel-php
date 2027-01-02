#!/usr/bin/env bash
# The scripts that publish, from the packages to what a server downloads, in a
# small repository of its own. Nothing is signed by rpm nor installed here: the CI
# does both (scripts/test-index.sh, scripts/check-channel.sh).
set -u
cd "$(dirname "$0")/.." || exit 2

XR_PHP="${XR_PHP:?the path of xr-php}"
export XR_PHP
unset GITHUB_OUTPUT
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
failed=0
# expect yes|no NAME COMMAND...
expect() {
    local wanted="$1" name="$2" got=no
    shift 2
    [ ! -e "$work/log" ] || mv "$work/log" "$work/before"
    if "$@" > "$work/log" 2>&1; then got=yes; fi
    if [ "$got" = "$wanted" ]; then
        echo "ok   $name"
    else
        echo "FAIL $name"
        sed 's/^/     /' "$work/log"
        failed=1
    fi
}
# Did the one before this one say it?
said() { grep -F "$1" "$work/before"; }

# A copy of this one, with keys made here. "origin" is GitHub, and "store" is where
# the files of the releases are.
here="$work/here"
mkdir -p "$here" "$work/store" "$work/bin"
cp -R recipes scripts tests "$here/"
for channel in testing stable; do
    mkdir -p "$here/keys/$channel"
    "$XR_PHP" new-key --name "php-$channel-test" --private "$work/$channel.key" --public "$here/keys/$channel/index.pub" > /dev/null
    echo "a public key" > "$here/keys/$channel/packages.asc"
done
git init -q --bare "$work/origin"
cd "$here" || exit 2
save() {
    git add -A
    git -c user.name=test -c user.email=test@example.org commit -q -m "$1"
    git push -q "$work/origin" HEAD:refs/heads/main
}
git init -q
save start
export XR_REPOSITORY="$work/origin" XR_BASE="file://$work/store" XR_WAIT=0 STORE="$work/store"

# Signing makes another file, and that is all that matters here.
cat > "$work/sign" << 'SIGN'
for file in "$2"*.rpm; do echo "signed, $XR_PACKAGES_KEY" >> "$file"; done
SIGN
export XR_SIGN_PACKAGES="$work/sign"
# The releases of GitHub: a directory for each one, and a tag when it is no draft.
cat > "$work/bin/gh" << 'GH'
#!/usr/bin/env bash
set -eu
action="$2" tag="$3"
shift 3
files=() draft=no
while [ $# -gt 0 ]; do
    case "$1" in
        --draft) draft=yes ;;
        --target | --title | --notes | --notes-file | --json | --jq) shift ;;
        --*) ;;
        *) files+=("$1") ;;
    esac
    shift
done
at="$STORE/$tag"
tag_it() { git -C "$XR_REPOSITORY" tag "$tag" main; }
case "$action" in
    view) [ -d "$at" ]; if [ -e "$at/draft" ]; then echo true; else echo false; fi ;;
    delete) rm -rf "$at" ;;
    create)
        [ ! -d "$at" ]
        mkdir "$at"
        if [ "$draft" = yes ]; then touch "$at/draft"; else tag_it; fi ;;
    edit) rm "$at/draft"; tag_it ;;
esac
for file in ${files[@]+"${files[@]}"}; do
    if [ "$action" = create ] && [ -n "${BREAK:-}" ]; then exit 1; fi
    cp "$file" "$at/"
done
GH
# A server that only looks at what arrived.
cat > "$work/bin/docker" << 'DOCKER'
#!/usr/bin/env bash
echo "installed"
DOCKER
chmod +x "$work/bin/gh" "$work/bin/docker"
PATH="$work/bin:$PATH"

# As if everything had been compiled, again, and in no way the same.
compile() {
    local file
    rm -rf out/packages
    mkdir -p out/packages/almalinux-9 out/packages/almalinux-10
    while IFS= read -r file; do
        case "$file" in
            *.el9.*) echo "$file $RANDOM" > "out/packages/almalinux-9/$file" ;;
            *) echo "$file $RANDOM" > "out/packages/almalinux-10/$file" ;;
        esac
    done < <("$XR_PHP" index --channel testing --packages out/packages --into out/x 2>&1 | sed -n 's/^  \(.*\) was not made$/\1/p')
}
release() {
    local key
    key="$(cat "$work/$1.key")"
    rm -rf out/channel
    bash scripts/fetch-published.sh "$1" out/published &&
        XR_INDEX_KEY="$key" XR_PACKAGES_KEY="key of $1" bash scripts/make-channel.sh "$1" out/packages out/published out/channel &&
        bash scripts/publish-channel.sh "$1" out/channel "${2:-$(git rev-parse HEAD)}"
}
count() { find "$work/store/$1" -name '*.rpm' | wc -l | tr -d ' '; }
places() { "$XR_PHP" index-files "$work/store/testing/index.json" | cut -d / -f 1 | sort | uniq -c | tr -s ' ' | tr '\n' ';'; }

mkdir out
compile
all="$(find out/packages -name '*.rpm' | wc -l | tr -d ' ')"
expect yes "nothing was published, and no number is missing" bash scripts/check-numbers.sh
expect yes "the first time, everything is published" release testing
expect yes "all of it is there" [ "$(count testing-1)" = "$all" ]
expect yes "a server takes it" bash scripts/check-channel.sh testing almalinux-10 1
expect no "and does not wait for ever for the next one" bash scripts/check-channel.sh testing almalinux-10 2
expect no "stable has nothing" bash scripts/check-channel.sh stable almalinux-10

echo "# a comment" >> recipes/extensions/redis.toml
save comment
expect yes "a comment changes no package" bash scripts/check-numbers.sh
sed -i.bak 's/^configure = \[/configure = ["--disable-redis-zstd", /' recipes/extensions/redis.toml
rm recipes/extensions/redis.toml.bak
save change
expect no "a change without a new number is refused" bash scripts/check-numbers.sh
expect yes "and it says which one" said "xr-php84-redis on almalinux-9 changed"
git checkout -q HEAD~1 -- recipes
sed -i.bak 's/^release = 1$/release = 2/' recipes/extensions/redis.toml
rm recipes/extensions/redis.toml.bak
save number
expect yes "with the number, it is good" bash scripts/check-numbers.sh
compile
expect yes "the second time" release testing
lines="$(find recipes/versions -name '*.toml' | wc -l | tr -d ' ')"
expect yes "only what has a new number is published" [ "$(count testing-2)" = "$((lines * 2))" ]
expect yes "and the others stay where they are" [ "$(places)" = " $((all - lines * 2)) testing-1; $((lines * 2)) testing-2;" ]
expect yes "a server takes the two together" bash scripts/check-channel.sh testing almalinux-9 2

expect yes "nothing changed, and the index is new" release testing
expect yes "with no package" [ "$(count testing-3)" = 0 ]
expect yes "with main somewhere else, nothing is published" release testing "$(git rev-parse HEAD~1)"
expect yes "and it says so" said "is not at"
expect no "there is no number 4" test -e "$work/store/testing-4"
BREAK=yes expect no "one that stops halfway" release testing
expect yes "is not seen by anybody" test -e "$work/store/testing-4/draft"
expect yes "and the next one takes its place" release testing
expect no "without what it left" test -e "$work/store/testing-4/draft"

# Somebody who can write in the releases, and has no key.
package="$(find "$work/store/testing-1" -name 'xr-php84-gd-*.el10.*')"
cp "$package" "$work/good"
echo "something more" >> "$package"
expect no "a package that was changed is refused" bash scripts/check-channel.sh testing almalinux-10
cp "$work/good" "$package"
expect yes "and the right one is not" bash scripts/check-channel.sh testing almalinux-10
index="$work/store/testing-1/index.json"
sed -i.bak 's/"size": [0-9]*/"size": 1/' "$index"
expect yes "an old index that was changed is left out" bash scripts/fetch-published.sh testing out/published
expect no "it is not there" test -e out/published/testing-1
mv "$index.bak" "$index"
index="$work/store/testing-4/index.json"
cp "$index" "$work/index"
sed -i.bak 's/"size": [0-9]*/"size": 1/' "$index"
expect no "the last one, and nothing is published after it" release testing
cp "$work/index" "$index"
cp "$work/store/testing/index.json.sig" "$work/signature"
"$XR_PHP" new-key --name php-testing-test --private "$work/other.key" --public "$work/other.pub" > /dev/null
XR_INDEX_KEY="$(cat "$work/other.key")" "$XR_PHP" sign-index "$work/store/testing/index.json" --trust "$work/other.pub" > /dev/null
expect no "an index of another key is refused" bash scripts/check-channel.sh testing almalinux-10
cp "$work/signature" "$work/store/testing/index.json.sig"

if [ "$failed" -ne 0 ]; then
    echo "channel-test: FAILED"
    exit 1
fi
echo "channel-test: ok"
