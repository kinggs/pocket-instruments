#!/bin/sh
# What the release workflow checks and makes (docs/DECISIONS.md D150, D152; docs/RELEASING.md),
# in one place, so `make test` and a dry run exercise the same lines a real tag runs.
#
#   release.sh versions               the one version: rack/plugin.json, term/Cargo.toml and
#                                     term/Cargo.lock agree on 2.MINOR.REVISION; prints it
#   release.sh tag <tag>              the tag is v<version> or v<version>-<suffix>; prints the
#                                     changelog section it needs (the tag without its v)
#   release.sh debversion <tag>       the .deb's Version from the tag (Kenny's ruling on issue 285):
#                                     v2.0.0 gives 2.0.0; v2.0.0-alpha.3 gives 2.0.0~alpha.3, as
#                                     Debian sorts ~ first (alpha.2 < alpha.3 < the release); any
#                                     other hyphen in the suffix becomes a dot, or Debian would read
#                                     what follows it as a revision (the dry run's v2.0.0-dry-run
#                                     gives 2.0.0~dry.run)
#   release.sh notes <section> <out>  the release notes: .github/release-notes.md's fixed words,
#                                     then CHANGELOG.md's section; refused if it has none
#   release.sh dry-section            the section a dry run's notes are made from: Unreleased if
#                                     it has a line, else the newest released one (just after a
#                                     release, that release's); refused if neither
#   release.sh files <dir>            exactly the release's files in <dir> (D150 item 3, and the
#                                     .deb of D181 item 2); writes SHA256SUMS
#   release.sh words                  README.md's install words are .github/release-notes.md's
#
# A refusal exits 1 and says why; misuse exits 2. RELEASE_ROOT names another tree to read
# (.github/release-test.sh plants faults in a copy). POSIX sh: dash runs it on GitHub's Ubuntu.
#
# SPDX-License-Identifier: MIT
set -eu
root=${RELEASE_ROOT:-$(cd "$(dirname "$0")/.." && pwd)}

refuse() { echo "release: $*" >&2; exit 1; }
usage() { echo "usage: release.sh versions | tag <tag> | debversion <tag> | notes <section> <out> | dry-section | files <dir> | words" >&2; exit 2; }

versions() {
    plugin=$(sed -n 's/^  "version": "\([^"]*\)",*$/\1/p' "$root/rack/plugin.json")
    # The first version line of term/Cargo.toml is the [package]'s.
    term=$(sed -n 's/^version = "\([^"]*\)"$/\1/p' "$root/term/Cargo.toml" | sed -n 1p)
    lock=$(awk '/^name = "pocket-instruments"$/ { getline; sub(/^version = "/, ""); sub(/"$/, ""); print; exit }' "$root/term/Cargo.lock")
    [ -n "$plugin" ] || refuse "no version in rack/plugin.json"
    echo "$plugin" | grep -Eqx '2\.(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)' ||
        refuse "rack/plugin.json's version $plugin is not 2.MINOR.REVISION (VCV's form, the major Rack's: R88, R123; D150 item 2)"
    [ "$term" = "$plugin" ] || refuse "term/Cargo.toml says $term, rack/plugin.json $plugin: one version for both (D150 item 2)"
    [ "$lock" = "$plugin" ] || refuse "term/Cargo.lock says $lock for pocket-instruments, rack/plugin.json $plugin (build term/ once to update it)"
    echo "$plugin"
}

case ${1:-} in
versions)
    [ $# -eq 1 ] || usage
    versions
    ;;
tag)
    [ $# -eq 2 ] || usage
    v=$(versions)
    t=$2
    case $t in
    "v$v") ;;
    "v$v"-*) echo "${t#"v$v"-}" | grep -Eqx '[0-9A-Za-z][0-9A-Za-z.-]*' || refuse "the tag $t has a suffix that is not letters, digits, dots and hyphens" ;;
    *) refuse "the tag $t is not v$v or v$v-<suffix>: rack/plugin.json and term/Cargo.toml say $v (D132 item 1, D150 item 2)" ;;
    esac
    echo "${t#v}"
    ;;
debversion)
    [ $# -eq 2 ] || usage
    full=$(sh "$0" tag "$2") || exit 1
    v=$(versions)
    case $full in
    "$v") echo "$v" ;;
    *) echo "$v~$(echo "${full#"$v"-}" | tr - .)" ;;
    esac
    ;;
notes)
    [ $# -eq 3 ] || usage
    sec=$2 out=$3
    # The lines under "## [<section>]" up to the next "## [" or the links at the foot, with the
    # blank lines at either end dropped.
    body=$(awk -v want="## [$sec]" '
        index($0, want) == 1 { on = 1; found = 1; next }
        on && (/^## \[/ || /^\[[^]]*\]: /) { on = 0 }
        on { print }
        END { exit found ? 0 : 3 }' "$root/CHANGELOG.md") || refuse "CHANGELOG.md has no section \"## [$sec]\": write what changed before the tag (D150 item 5)"
    printf '%s\n' "$body" | grep -q '[^[:space:]]' || refuse "CHANGELOG.md's section [$sec] is empty: write what changed before the tag (D150 item 5)"
    # A line kept for a pull request not merged yet is written "NOT YET MERGED"; a release's own
    # section may not hold one (Unreleased, on a dry run, may).
    if [ "$sec" != Unreleased ] && printf '%s\n' "$body" | grep -q 'NOT YET MERGED'; then
        refuse "CHANGELOG.md's section [$sec] still has a line marked NOT YET MERGED: merge it or take it out"
    fi
    {
        cat "$root/.github/release-notes.md"
        echo
        if [ "$sec" = Unreleased ]; then echo "## What changed (unreleased: a dry run)"; else echo "## What changed in $sec"; fi
        echo
        printf '%s\n' "$body" | sed -e '/[^[:space:]]/,$!d' | awk '{ a[NR] = $0 } /[^[:space:]]/ { last = NR } END { for (i = 1; i <= last; i++) print a[i] }'
    } > "$out"
    ;;
dry-section)
    [ $# -eq 1 ] || usage
    # A dry run's notes: Unreleased if it has a line; otherwise, just after a release, the newest
    # released section, so the dry run rehearses that release's notes. Refused if neither.
    awk '
        /^## \[Unreleased\]/ { inu = 1; next }
        /^## \[/ { if (inu && !lines) { s = $0; sub(/^## \[/, "", s); sub(/\].*$/, "", s); print s; found = 1; exit } inu = 0 }
        /^\[[^]]*\]: / { inu = 0 }
        inu && /[^[:space:]]/ { lines = 1 }
        END { if (found) exit 0; if (lines) { print "Unreleased"; exit 0 } exit 3 }' "$root/CHANGELOG.md" ||
        refuse "CHANGELOG.md has nothing for a dry run: Unreleased is empty and no version is released below it"
    ;;
files)
    [ $# -eq 2 ] || usage
    dir=$2
    v=$(versions)
    want="Showcase.vcv pocket-instruments-$v-lin-x64.tar.gz pocket-instruments_${v}_amd64.deb"
    for p in lin-x64 win-x64 mac-x64 mac-arm64; do want="$want pocket-instruments-$v-$p.vcvplugin"; done
    want=$(printf '%s\n' $want | sort | xargs)
    have=$(cd "$dir" && for f in *; do [ -e "$f" ] && printf '%s\n' "$f"; done | grep -vx SHA256SUMS | sort | xargs)
    [ "$have" = "$want" ] || refuse "the files are not the release's (D150 item 3, D181 item 2).
  Expected: $want
  Found:    $have"
    (cd "$dir" && sha256sum -- $want > SHA256SUMS && sha256sum -c --quiet SHA256SUMS)
    cat "$dir/SHA256SUMS"
    ;;
words)
    [ $# -eq 1 ] || usage
    # The lines between the two markers; each marker exactly once, the start before the end.
    block() { awk '/^<!-- install words[: ]/ { on = 1; n++; next } /^<!-- \/install words -->$/ { if (on) e++; on = 0; next } on { print } END { exit (n == 1 && e == 1 && !on) ? 0 : 3 }' "$1"; }
    a=$(block "$root/.github/release-notes.md") || refuse ".github/release-notes.md does not hold the install words once between their two markers"
    b=$(block "$root/README.md") || refuse "README.md does not hold the install words once between their two markers"
    [ "$a" = "$b" ] || {
        printf '%s\n' "$a" > "${TMPDIR:-/tmp}/release-words-notes.$$"
        printf '%s\n' "$b" > "${TMPDIR:-/tmp}/release-words-readme.$$"
        diff "${TMPDIR:-/tmp}/release-words-notes.$$" "${TMPDIR:-/tmp}/release-words-readme.$$" >&2 || true
        rm -f "${TMPDIR:-/tmp}/release-words-notes.$$" "${TMPDIR:-/tmp}/release-words-readme.$$"
        refuse "README.md's install words differ from .github/release-notes.md's (above): copy them across (D150 item 6)"
    }
    ;;
*) usage ;;
esac
