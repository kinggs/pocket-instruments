#!/bin/sh
# The release workflow's refusals, shown on its own logic (.github/release.sh): a copy of the
# files it reads is made in a scratch folder, one fault is planted at a time, and each must be
# refused with its reason, after the unplanted copy has passed. `make test` runs this, and so
# does every dry run of .github/workflows/release.yml.
#
#   release-test.sh
#
# SPDX-License-Identifier: MIT
set -eu
here=$(cd "$(dirname "$0")" && pwd)
repo=$(cd "$here/.." && pwd)
scratch=$(mktemp -d)
trap 'rm -rf -- "${scratch:?}"' EXIT
n=0

fresh() {
    rm -rf -- "${scratch:?}/root" "${scratch:?}/dist"
    mkdir -p "$scratch/root/rack" "$scratch/root/term" "$scratch/root/.github" "$scratch/dist"
    cp "$repo/rack/plugin.json" "$scratch/root/rack/"
    cp "$repo/term/Cargo.toml" "$repo/term/Cargo.lock" "$scratch/root/term/"
    cp "$repo/CHANGELOG.md" "$repo/README.md" "$scratch/root/"
    cp "$repo/.github/release-notes.md" "$scratch/root/.github/"
    v=$(RELEASE_ROOT="$scratch/root" sh "$here/release.sh" versions)
    for f in Showcase.vcv "pocket-instruments-$v-lin-x64.tar.gz" "pocket-instruments-$v-lin-x64.vcvplugin" \
        "pocket-instruments-$v-win-x64.vcvplugin" "pocket-instruments-$v-mac-x64.vcvplugin" "pocket-instruments-$v-mac-arm64.vcvplugin"; do
        echo "$f" > "$scratch/dist/$f"
    done
    # A released section after Unreleased, as the commit before a tag has it (at the foot, so
    # Unreleased keeps whatever the real file says).
    { echo; echo "## [$v-alpha.9] - 2026-12-31"; echo; echo "### Fixed"; echo; echo "- A planted line."; } >> "$scratch/root/CHANGELOG.md"
}
run() { RELEASE_ROOT="$scratch/root" sh "$here/release.sh" "$@"; }
pass() { # <what> <command...>
    what=$1; shift
    "$@" > "$scratch/out" 2>&1 || { echo "release-test: $what was refused, and should pass:"; cat "$scratch/out"; exit 1; }
    n=$((n + 1))
}
refused() { # <what> <words the refusal must say> <command...>
    what=$1 words=$2; shift 2
    if "$@" > "$scratch/out" 2>&1; then echo "release-test: $what passed, and should be refused"; exit 1; fi
    grep -qF -- "$words" "$scratch/out" || { echo "release-test: $what was refused, but not for \"$words\":"; cat "$scratch/out"; exit 1; }
    n=$((n + 1))
    echo "  refused, $what: $(grep -F -- "$words" "$scratch/out" | sed -n 1p | sed 's/^release: //')"
}

echo "release-test: the unplanted copy"
fresh
pass "the versions" run versions
pass "the tag v$v" run tag "v$v"
pass "the tag v$v-alpha.1" run tag "v$v-alpha.1"
pass "the notes for the released section" run notes "$v-alpha.9" "$scratch/notes.md"
grep -qx -- "- A planted line." "$scratch/notes.md" || { echo "release-test: the notes do not hold the section"; exit 1; }
grep -qx "## What changed in $v-alpha.9" "$scratch/notes.md" || { echo "release-test: the notes have no heading for the section"; exit 1; }
pass "the notes for Unreleased" run notes Unreleased "$scratch/notes.md"
pass "the release's files" run files "$scratch/dist"
[ "$(wc -l < "$scratch/dist/SHA256SUMS")" -eq 6 ] || { echo "release-test: SHA256SUMS does not hold six files"; exit 1; }
pass "the install words" run words

echo "release-test: one fault at a time"
fresh
refused "a tag of another version" "is not v$v or v$v-<suffix>" run tag v2.9.0-alpha.1
refused "a tag without its v" "is not v$v" run tag "$v-alpha.1"
refused "a tag that only starts with the version" "is not v$v" run tag "v${v}1"
refused "a tag whose suffix has a slash" "has a suffix" run tag "v$v-alpha/1"
sed -i 's/^version = ".*"$/version = "2.9.0"/' "$scratch/root/term/Cargo.toml"
refused "term/Cargo.toml at another version" "term/Cargo.toml says 2.9.0" run tag "v$v-alpha.1"
fresh
sed -i 's/^  "version": ".*",$/  "version": "2.9.0",/' "$scratch/root/rack/plugin.json"
refused "rack/plugin.json at another version" "term/Cargo.toml says $v, rack/plugin.json 2.9.0" run versions
fresh
sed -i 's/^  "version": ".*",$/  "version": "2.0.0-alpha.1",/' "$scratch/root/rack/plugin.json"
refused "a suffix in rack/plugin.json" "is not 2.MINOR.REVISION" run versions
fresh
awk '/^name = "pocket-instruments"$/ { print; getline; print "version = \"0.0.1\""; next } { print }' "$repo/term/Cargo.lock" > "$scratch/root/term/Cargo.lock"
refused "a stale term/Cargo.lock" "term/Cargo.lock says 0.0.1" run versions
fresh
refused "a tag with no changelog section" "has no section \"## [$v-alpha.2]\"" run notes "$v-alpha.2" "$scratch/notes.md"
{ echo; echo "## [$v-alpha.7] - 2026-12-29"; echo; echo "- ⚠ NOT YET MERGED (#1): a planted line."; } >> "$scratch/root/CHANGELOG.md"
refused "a line for a pull request not merged" "still has a line marked NOT YET MERGED" run notes "$v-alpha.7" "$scratch/notes.md"
{ echo; echo "## [$v-alpha.8] - 2026-12-30"; echo; } >> "$scratch/root/CHANGELOG.md"
refused "an empty changelog section" "section [$v-alpha.8] is empty" run notes "$v-alpha.8" "$scratch/notes.md"
fresh
rm "$scratch/dist/pocket-instruments-$v-mac-arm64.vcvplugin"
refused "a missing plugin file" "the files are not the release's" run files "$scratch/dist"
fresh
rm "$scratch/dist/pocket-instruments-$v-lin-x64.tar.gz"
refused "a missing terminal program" "the files are not the release's" run files "$scratch/dist"
fresh
echo x > "$scratch/dist/stray.txt"
refused "a file too many" "the files are not the release's" run files "$scratch/dist"
fresh
sed -i '0,/^1\. /s/^1\. /1.  /' "$scratch/root/README.md"
refused "README.md's install words changed" "differ from .github/release-notes.md's" run words
fresh
sed -i '/^<!-- \/install words -->$/d' "$scratch/root/README.md"
refused "README.md without its end marker" "README.md does not hold the install words" run words

echo "release-test: $n checks, every planted fault refused for its reason."
