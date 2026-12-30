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
    rm -rf -- "${scratch:?}/root" "${scratch:?}/dist" "${scratch:?}/got"
    mkdir -p "$scratch/root/rack" "$scratch/root/term" "$scratch/root/.github" "$scratch/root/docs" "$scratch/dist"
    tags=
    # The table of docs/RELEASING.md's Versions, its own for the same reason as the changelog
    # below: the real row will one day name the version the files carry.
    listed none
    cp "$repo/rack/plugin.json" "$scratch/root/rack/"
    cp "$repo/term/Cargo.toml" "$repo/term/Cargo.lock" "$scratch/root/term/"
    cp "$repo/CHANGELOG.md" "$repo/README.md" "$scratch/root/"
    cp "$repo/.github/release-notes.md" "$scratch/root/.github/"
    v=$(RELEASE_ROOT="$scratch/root" sh "$here/release.sh" versions)
    for f in Showcase.vcv "pocket-instruments-$v-lin-x64.tar.gz" "pocket-instruments_${v}_amd64.deb" "pocket-instruments-$v-lin-x64.vcvplugin" \
        "pocket-instruments-$v-win-x64.vcvplugin" "pocket-instruments-$v-mac-x64.vcvplugin" "pocket-instruments-$v-mac-arm64.vcvplugin"; do
        echo "$f" > "$scratch/dist/$f"
    done
    # A changelog of its own, so no check here hangs on what the real file's Unreleased holds
    # today (empty just after a release, full between releases): a line under Unreleased, and a
    # released section below it.
    {
        echo "# Changelog"; echo; echo "## [Unreleased]"; echo; echo "### Added"; echo; echo "- A planted unreleased line."
        echo; echo "## [$v-alpha.9] - 2026-12-31"; echo; echo "### Fixed"; echo; echo "- A planted line."
    } > "$scratch/root/CHANGELOG.md"
}
# listed <version or none>: the scratch docs/RELEASING.md, with that in the Library's row.
listed() {
    {
        echo "| Channel | Last version | Since |"; echo "|---|---|---|"
        echo "| Released without a suffix | none | |"; echo "| Listed in the VCV Library | $1 | |"
    } > "$scratch/root/docs/RELEASING.md"
}
# setversion <version>: the three files of the scratch copy carry it.
setversion() {
    sed -i "s/^  \"version\": \".*\",\$/  \"version\": \"$1\",/" "$scratch/root/rack/plugin.json"
    sed -i "0,/^version = \".*\"\$/s//version = \"$1\"/" "$scratch/root/term/Cargo.toml"
    awk -v v="$1" '/^name = "pocket-instruments"$/ { print; getline; print "version = \"" v "\""; next } { print }' "$scratch/root/term/Cargo.lock" > "$scratch/c" && mv "$scratch/c" "$scratch/root/term/Cargo.lock"
}
# The state just after a release: Unreleased left empty, its lines moved under the version.
released() {
    awk '/^## \[Unreleased\]/ { print; print ""; skip = 1; next } /^## \[/ { skip = 0 } !skip { print }' \
        "$scratch/root/CHANGELOG.md" > "$scratch/c" && mv "$scratch/c" "$scratch/root/CHANGELOG.md"
}
# What a draft gives back (D183 item 1): the release's files and their SHA256SUMS, written by
# `release.sh files`, copied to $scratch/got as if downloaded from the draft.
drafted() {
    run files "$scratch/dist" > /dev/null
    rm -rf -- "${scratch:?}/got"
    cp -R "$scratch/dist" "$scratch/got"
}
# What tar lists in the terminal's tarball, and in the .deb's two parts (dpkg-deb names each from ./),
# in the order it lists them, folders among them. `inside <part>` is that listing through the check.
packed() {
    t=pocket-instruments-$v-lin-x64
    printf '%s\n' "$t/" "$t/CREDITS.md" "$t/LICENSE" "$t/THIRD-PARTY-LICENSES.txt" "$t/pocket-instruments" \
        "$t/rust-std-COPYRIGHT.html" "$t/stmlib-plaits-MIT.txt" > "$scratch/tarball"
    printf '%s\n' ./ ./usr/ ./usr/bin/ ./usr/bin/pocket-instruments ./usr/share/ ./usr/share/doc/ ./usr/share/doc/pocket-instruments/ \
        ./usr/share/doc/pocket-instruments/CREDITS.md ./usr/share/doc/pocket-instruments/LICENSE \
        ./usr/share/doc/pocket-instruments/THIRD-PARTY-LICENSES.txt ./usr/share/doc/pocket-instruments/copyright \
        ./usr/share/doc/pocket-instruments/rust-std-COPYRIGHT.html ./usr/share/doc/pocket-instruments/stmlib-plaits-MIT.txt > "$scratch/deb"
    printf '%s\n' ./ ./control ./md5sums > "$scratch/deb-control"
}
inside() { run packed "$1" < "$scratch/$1"; }
# $tags stands for the repository's tags, so no check here reads the real ones.
run() { RELEASE_ROOT="$scratch/root" RELEASE_TAGS="$tags" sh "$here/release.sh" "$@"; }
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
# The version goes up (D182 rule 4; issue 286): test builds and the tag itself do not count
# against a release, and versions are compared as numbers.
tags="v$v-alpha.1 v$v-alpha.2 v$v"
pass "the release v$v after its test builds, its own tag among the tags" run tag "v$v"
pass "the Library's row, none" run listed
[ "$(cat "$scratch/out")" = none ] || { echo "release-test: the Library's row reads $(cat "$scratch/out"), not none"; exit 1; }
setversion 2.10.0
tags="v2.9.0 v2.9.3 v2.10.0-alpha.1"
listed '`2.9.3`'
pass "the release v2.10.0 after v2.9.3, with 2.9.3 listed" run tag v2.10.0
pass "the test build v2.10.0-alpha.2 with 2.9.3 listed" run tag v2.10.0-alpha.2
pass "the Library's row, a version" run listed
[ "$(cat "$scratch/out")" = 2.9.3 ] || { echo "release-test: the Library's row reads $(cat "$scratch/out"), not 2.9.3"; exit 1; }
fresh
# The .deb's Version (issue 285): Debian's ~ for a test build's suffix, nothing for a release.
for pair in "v$v=$v" "v$v-alpha.3=$v~alpha.3" "v$v-dry-run=$v~dry.run"; do
    pass "the .deb's version for ${pair%%=*}" run debversion "${pair%%=*}"
    [ "$(cat "$scratch/out")" = "${pair#*=}" ] || { echo "release-test: the tag ${pair%%=*} gives the .deb's version $(cat "$scratch/out"), not ${pair#*=}"; exit 1; }
done
pass "the notes for the released section" run notes "$v-alpha.9" "$scratch/notes.md"
grep -qx -- "- A planted line." "$scratch/notes.md" || { echo "release-test: the notes do not hold the section"; exit 1; }
grep -qx "## What changed in $v-alpha.9" "$scratch/notes.md" || { echo "release-test: the notes have no heading for the section"; exit 1; }
pass "the notes for Unreleased, with a line" run notes Unreleased "$scratch/notes.md"
grep -qx -- "- A planted unreleased line." "$scratch/notes.md" || { echo "release-test: the notes do not hold Unreleased"; exit 1; }
pass "a dry run's section, Unreleased with a line" run dry-section
[ "$(cat "$scratch/out")" = Unreleased ] || { echo "release-test: a dry run with a line under Unreleased reads $(cat "$scratch/out")"; exit 1; }
pass "the release's files" run files "$scratch/dist"
[ "$(wc -l < "$scratch/dist/SHA256SUMS")" -eq 7 ] || { echo "release-test: SHA256SUMS does not hold seven files"; exit 1; }
pass "the install words" run words
drafted
pass "the files downloaded from the draft" run drafted "$scratch/dist" "$scratch/got"
# What is inside the terminal's two downloads (issue 334), as tar lists it: folders are not files.
packed
pass "the tarball's files" inside tarball
pass "the .deb's files" inside deb
pass "the .deb's control files" inside deb-control

echo "release-test: just after a release (Unreleased empty, the version below it)"
fresh
released
refused "the notes for an empty Unreleased" "section [Unreleased] is empty" run notes Unreleased "$scratch/notes.md"
pass "a dry run's section, just after a release" run dry-section
[ "$(cat "$scratch/out")" = "$v-alpha.9" ] || { echo "release-test: a dry run just after a release reads $(cat "$scratch/out"), not $v-alpha.9"; exit 1; }
pass "the tag of that release" run tag "v$v-alpha.9"
pass "the notes of that release" run notes "$v-alpha.9" "$scratch/notes.md"
grep -qx -- "- A planted line." "$scratch/notes.md" || { echo "release-test: the released notes do not hold the section"; exit 1; }
pass "the release's files, just after a release" run files "$scratch/dist"
pass "the install words, just after a release" run words
# A change not yet gathered (D197): a dry run's notes hold it, a release's are refused.
mkdir "$scratch/root/changes"
printf '### Fixed\n\n- A planted ungathered line.\n' > "$scratch/root/changes/planted.md"
pass "a dry run's section, with a file in changes/" run dry-section
[ "$(cat "$scratch/out")" = Unreleased ] || { echo "release-test: a dry run with a file in changes/ reads $(cat "$scratch/out"), not Unreleased"; exit 1; }
pass "the notes for Unreleased, from changes/" run notes Unreleased "$scratch/notes.md"
grep -qx -- "- A planted ungathered line." "$scratch/notes.md" || { echo "release-test: a dry run's notes do not hold changes/"; exit 1; }
refused "a release with a file left in changes/" "not gathered into CHANGELOG.md" run notes "$v-alpha.9" "$scratch/notes.md"
echo "- No heading." > "$scratch/root/changes/planted.md"
refused "a file in changes/ out of form" "changes/ could not be gathered" run dry-section
rm -r -- "${scratch:?}/root/changes"
printf '# Changelog\n\n## [Unreleased]\n\n' > "$scratch/root/CHANGELOG.md"
refused "a dry run with nothing to rehearse" "nothing for a dry run" run dry-section

echo "release-test: the real CHANGELOG.md, as it is"
pass "a dry run's section of the real file" env RELEASE_ROOT="$repo" sh "$here/release.sh" dry-section
real=$(cat "$scratch/out")
pass "a dry run's notes from the real file ($real)" env RELEASE_ROOT="$repo" sh "$here/release.sh" notes "$real" "$scratch/notes.md"
echo "  a dry run today reads CHANGELOG.md's [$real]"

echo "release-test: the real docs/RELEASING.md, as it is"
pass "the Library's row of the real file" env RELEASE_ROOT="$repo" sh "$here/release.sh" listed
echo "  the VCV Library lists: $(cat "$scratch/out")"

echo "release-test: one fault at a time"
fresh
refused "a tag of another version" "is not v$v or v$v-<suffix>" run tag v2.9.0-alpha.1
refused "a tag without its v" "is not v$v" run tag "$v-alpha.1"
refused "a tag that only starts with the version" "is not v$v" run tag "v${v}1"
refused "a tag whose suffix has a slash" "has a suffix" run tag "v$v-alpha/1"
# The version does not go up (D182 rule 4; issue 286).
tags="v$v-alpha.1 v2.0.0 v999.0.0"
refused "a release not higher than one already tagged" "is not higher than v999.0.0, the newest release already tagged" run tag "v$v"
refused "a test build not higher than a release already tagged" "is not higher than v999.0.0, the newest release already tagged" run tag "v$v-alpha.1"
tags="v$v-alpha.1 v$v"
refused "a test build of a version already released" "which is not higher than v$v, the newest release already tagged" run tag "v$v-beta.1"
pass "a dry run of a version already released (a dry run publishes nothing)" run tag "v$v-dry-run"
tags=
listed "$v"
refused "a release of the version the Library lists" "is not higher than $v, the version listed in the VCV Library" run tag "v$v"
refused "a test build of the version the Library lists" "is not higher than $v, the version listed in the VCV Library" run tag "v$v-alpha.1"
pass "a dry run of the version the Library lists" run tag "v$v-dry-run"
pass "a dry run's .deb version, the version listed" run debversion "v$v-dry-run"
refused "a .deb's version for a version the Library lists" "the version listed in the VCV Library" run debversion "v$v-alpha.1"
listed soon
refused "a Library row that is not a version" "neither none nor a version" run tag "v$v"
rm "$scratch/root/docs/RELEASING.md"
refused "no Library row" "does not hold exactly one row" run tag "v$v"
fresh
setversion 2.9.0
tags="v2.10.0"
refused "v2.9.0 after v2.10.0 (numbers, not text)" "is not higher than v2.10.0" run tag v2.9.0
tags=
listed 2.10.0
refused "2.9.0 with 2.10.0 listed (numbers, not text)" "is not higher than 2.10.0" run tag v2.9.0-alpha.1
fresh
refused "a .deb's version for a tag of another version" "is not v$v or v$v-<suffix>" run debversion v2.9.0-alpha.1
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
rm "$scratch/dist/pocket-instruments_${v}_amd64.deb"
refused "a missing .deb" "the files are not the release's" run files "$scratch/dist"
fresh
mv "$scratch/dist/pocket-instruments_${v}_amd64.deb" "$scratch/dist/pocket-instruments-$v-amd64.deb"
refused "a .deb not in Debian's form of name" "the files are not the release's" run files "$scratch/dist"
fresh
echo x > "$scratch/dist/stray.txt"
refused "a file too many" "the files are not the release's" run files "$scratch/dist"
# What is inside the terminal's two downloads (issue 334): a file too many, a file missing.
fresh
packed
echo "$t/cpal-LICENSE-Apache-2.0.txt" >> "$scratch/tarball"
refused "a file too many in the tarball" "the tarball holds a file it should not: $t/cpal-LICENSE-Apache-2.0.txt" inside tarball
packed
sed -i '/THIRD-PARTY/d' "$scratch/tarball"
refused "a file missing from the tarball" "the tarball lacks a file: $t/THIRD-PARTY-LICENSES.txt" inside tarball
packed
sed -i '/stmlib/d' "$scratch/tarball"
refused "stmlib's notice missing from the tarball" "the tarball lacks a file: $t/stmlib-plaits-MIT.txt" inside tarball
packed
sed -i '/rust-std/d' "$scratch/deb"
refused "the Rust standard library's notices missing from the .deb" "the .deb lacks a file: ./usr/share/doc/pocket-instruments/rust-std-COPYRIGHT.html" inside deb
packed
echo "stray.txt" >> "$scratch/tarball"
refused "a file outside the tarball's folder" "the tarball holds a file it should not: stray.txt" inside tarball
: > "$scratch/tarball"
refused "a tarball that lists nothing" "the tarball lacks a file: $t/CREDITS.md" inside tarball
packed
echo "./usr/share/doc/pocket-instruments/a stray file" >> "$scratch/deb"
refused "a file too many in the .deb" "the .deb holds a file it should not: ./usr/share/doc/pocket-instruments/a stray file" inside deb
packed
sed -i '/copyright/d' "$scratch/deb"
refused "a file missing from the .deb" "the .deb lacks a file: ./usr/share/doc/pocket-instruments/copyright" inside deb
packed
echo ./postinst >> "$scratch/deb-control"
refused "a script in the .deb that apt would run" "the .deb's control part holds a file it should not: ./postinst" inside deb-control
refused "a part that is not one of the three" "usage" run packed plugin
# The draft, checked before it is published (D183 item 1): what GitHub gives back must be what
# the run uploaded, file for file and byte for byte.
fresh
drafted
rm "$scratch/got/pocket-instruments-$v-win-x64.vcvplugin"
refused "a file missing from the draft" "the draft lacks a file the run uploaded" run drafted "$scratch/dist" "$scratch/got"
drafted
rm "$scratch/got/SHA256SUMS"
refused "SHA256SUMS missing from the draft" "the draft lacks a file the run uploaded" run drafted "$scratch/dist" "$scratch/got"
drafted
echo x > "$scratch/got/stray.txt"
refused "a file too many in the draft" "the draft holds a file that is not the release's" run drafted "$scratch/dist" "$scratch/got"
drafted
echo x > "$scratch/got/.hidden"
refused "a hidden file too many in the draft" "the draft holds a file that is not the release's" run drafted "$scratch/dist" "$scratch/got"
drafted
echo "planted" >> "$scratch/got/Showcase.vcv"
refused "a file in the draft that differs from its sum" "does not match its sum in this run's SHA256SUMS" run drafted "$scratch/dist" "$scratch/got"
drafted
# The same sums in another order: every file still matches, but it is not the file uploaded.
tac "$scratch/dist/SHA256SUMS" > "$scratch/got/SHA256SUMS"
refused "a SHA256SUMS in the draft that differs, its sums all true" "SHA256SUMS is not byte for byte the one this run wrote" run drafted "$scratch/dist" "$scratch/got"
drafted
echo "planted" >> "$scratch/got/pocket-instruments-$v-lin-x64.tar.gz"
echo "planted" >> "$scratch/got/SHA256SUMS"
refused "a changed file whose SHA256SUMS changed with it" "SHA256SUMS is not byte for byte the one this run wrote" run drafted "$scratch/dist" "$scratch/got"
fresh
sed -i '0,/^1\. /s/^1\. /1.  /' "$scratch/root/README.md"
refused "README.md's install words changed" "differ from .github/release-notes.md's" run words
fresh
sed -i '/^<!-- \/install words -->$/d' "$scratch/root/README.md"
refused "README.md without its end marker" "README.md does not hold the install words" run words

echo "release-test: $n checks, every planted fault refused for its reason."
