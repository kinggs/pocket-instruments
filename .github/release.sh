#!/bin/sh
# What the release workflow checks and makes (docs/DECISIONS.md D150, D152; docs/RELEASING.md),
# in one place, so `make test` and a dry run exercise the same lines a real tag runs.
#
#   release.sh versions               the one version: rack/plugin.json, term/Cargo.toml and
#                                     term/Cargo.lock agree on 2.MINOR.REVISION; prints it
#   release.sh tag <tag>              the tag is v<version> or v<version>-<suffix>; prints the
#                                     changelog section it needs (the tag without its v).
#                                     Refused when the version does not go up (D182 rule 4;
#                                     issue 286): a tag whose version is not higher than the
#                                     one `listed` prints, or than every other tag without a
#                                     suffix. The dry run's tag, v<version>-dry-run, is not held
#   release.sh listed                 the version the VCV Library lists, from the table in
#                                     docs/RELEASING.md's Versions; "none" until one is listed
#   release.sh debversion <tag>       the .deb's Version from the tag (Kenny's ruling on issue 285):
#                                     v2.0.0 gives 2.0.0; v2.0.0-alpha.3 gives 2.0.0~alpha.3, as
#                                     Debian sorts ~ first (alpha.2 < alpha.3 < the release); any
#                                     other hyphen in the suffix becomes a dot, or Debian would read
#                                     what follows it as a revision (the dry run's v2.0.0-dry-run
#                                     gives 2.0.0~dry.run)
#   release.sh notes <section> <out>  the release notes: .github/release-notes.md's fixed words,
#                                     then CHANGELOG.md's section; refused if it has none.
#                                     Unreleased is read with changes/ gathered into it (D197);
#                                     a release's notes are refused while changes/ holds a file
#   release.sh dry-section            the section a dry run's notes are made from: Unreleased if
#                                     it has a line, else the newest released one (just after a
#                                     release, that release's); refused if neither
#   release.sh files <dir>            exactly the release's files in <dir> (D150 item 3, and the
#                                     .deb of D181 item 2); writes SHA256SUMS
#   release.sh drafted <dir> <got>    the files downloaded from the draft into <got> are the ones
#                                     the run uploaded from <dir> (D183 item 1): exactly the
#                                     release's files and SHA256SUMS, none missing, none more; the
#                                     SHA256SUMS byte for byte <dir>'s; every file matching its sum
#   release.sh packed <part>          exactly the files the terminal's downloads hold (issue 334), from
#                                     the listing on standard input: `tarball` (tar -tzf), `deb`
#                                     (dpkg-deb --fsys-tarfile | tar -t) or `deb-control`
#                                     (--ctrl-tarfile); refused with the file's name for one
#                                     missing or one more. Folders are not counted
#   release.sh words                  README.md's install words are .github/release-notes.md's
#
# A refusal exits 1 and says why; misuse exits 2. RELEASE_ROOT names another tree to read
# (.github/release-test.sh plants faults in a copy), and RELEASE_TAGS the tags to read in place
# of the checkout's. POSIX sh: dash runs it on GitHub's Ubuntu.
#
# SPDX-License-Identifier: MIT
set -eu
root=${RELEASE_ROOT:-$(cd "$(dirname "$0")/.." && pwd)}

refuse() { echo "release: $*" >&2; exit 1; }
usage() { echo "usage: release.sh versions | tag <tag> | listed | debversion <tag> | notes <section> <out> | dry-section | files <dir> | drafted <dir> <got> | packed tarball|deb|deb-control | words" >&2; exit 2; }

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

# A version as tags and the table write it: MAJOR.MINOR.REVISION, no leading zeros.
vre='(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)'

# higher <a> <b>: true when version a is above version b, part by part as numbers, so 2.10.0 is
# above 2.9.0 (as text it is not).
higher() {
    oldifs=$IFS
    IFS=.
    # shellcheck disable=SC2086 # split on the dots
    set -- $1 $2
    IFS=$oldifs
    if [ "$1" -ne "$4" ]; then [ "$1" -gt "$4" ]; elif [ "$2" -ne "$5" ]; then [ "$2" -gt "$5" ]; else [ "$3" -gt "$6" ]; fi
}

# The version the VCV Library lists: the "Listed in the VCV Library" row of the table in
# docs/RELEASING.md's Versions (D182 rule 5). Prints it, or "none".
listed() {
    f=$root/docs/RELEASING.md
    rows=$(grep -c '^ *| Listed in the VCV Library |' "$f" 2>/dev/null) || true
    [ "$rows" = 1 ] || refuse "docs/RELEASING.md does not hold exactly one row \"| Listed in the VCV Library |\" (its Versions table, D182 rule 5)"
    l=$(sed -n 's/^ *| Listed in the VCV Library | *`\{0,1\}\([^ |`]*\)`\{0,1\} *|.*$/\1/p' "$f")
    [ "$l" = none ] || echo "$l" | grep -Eqx "$vre" ||
        refuse "docs/RELEASING.md's row \"Listed in the VCV Library\" says \"$l\", which is neither none nor a version (D182 rule 5)"
    echo "$l"
}

# The tags to hold a release against: RELEASE_TAGS when it is set (the test's, or a caller's
# own list), otherwise the tags this checkout holds. Where git cannot be asked there are none:
# the release workflow's check job fetches every tag and stops on a checkout that is shallow.
tags() {
    if [ -n "${RELEASE_TAGS+set}" ]; then
        # shellcheck disable=SC2086 # a list of words
        printf '%s\n' $RELEASE_TAGS
    else
        git -C "$root" tag --list 2>/dev/null || true
    fi
}

# The release's files for the one version, sorted, on one line (D150 item 3, D181 item 2).
wanted() {
    v=$(versions)
    w="Showcase.vcv pocket-instruments-$v-lin-x64.tar.gz pocket-instruments_${v}_amd64.deb"
    for p in lin-x64 win-x64 mac-x64 mac-arm64; do w="$w pocket-instruments-$v-$p.vcvplugin"; done
    # shellcheck disable=SC2086 # a list of words
    printf '%s\n' $w | sort | xargs
}

# The changes not yet gathered into CHANGELOG.md, a file a pull request (D197), on one line.
pending() { (cd "$root" && for f in changes/*.md; do [ -e "$f" ] && [ "$f" != changes/README.md ] && printf '%s\n' "$f"; done | xargs); }
# CHANGELOG.md, with any of those under Unreleased as `make changelog` would write them.
changelog() {
    if [ -z "$(pending)" ]; then cat "$root/CHANGELOG.md"; else node "$(dirname "$0")/../harness/records.mjs" changelog --root "$root"; fi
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
    # A version that has reached players is never used again (D182 rule 4; issue 286): Rack's
    # plugin manager and the Library offer a player only a higher version than the one they have.
    # The dry run's own tag, v<version>-dry-run, is not held: a dry run publishes nothing, and
    # held it would be refused on every pull request from the day a version is listed or
    # released until the version is raised (Kenny, 2026-12-07: "Just fix"). The workflow never
    # publishes a tag of that name.
    l=$(listed)
    if [ "$t" != "v$v-dry-run" ]; then
        [ "$l" = none ] || higher "$v" "$l" ||
            refuse "the tag $t carries the version $v, which is not higher than $l, the version listed in the VCV Library (docs/RELEASING.md, Versions): raise the version first (D182 rule 4)"
        # And above every release already tagged (a tag without a suffix), for a test build as
        # for a release: v2.0.0-beta.1 after v2.0.0 would reach players who have 2.0.0. The tag
        # itself may be among the tags: the workflow runs after it is pushed.
        newest=
        for o in $(tags | grep -Ex "v$vre" | grep -vxF "$t" || true); do
            if [ -z "$newest" ] || higher "${o#v}" "$newest"; then newest=${o#v}; fi
        done
        [ -z "$newest" ] || higher "$v" "$newest" ||
            refuse "the tag $t carries the version $v, which is not higher than v$newest, the newest release already tagged: raise the version first (D182 rule 4)"
    fi
    echo "${t#v}"
    ;;
listed)
    [ $# -eq 1 ] || usage
    listed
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
    left=$(pending)
    [ "$sec" = Unreleased ] || [ -z "$left" ] || refuse "not gathered into CHANGELOG.md, so the notes for [$sec] would leave them out: $left (make changelog, before the tag: D197)"
    log=$(changelog) || refuse "changes/ could not be gathered (above): make check-records"
    # The lines under "## [<section>]" up to the next "## [" or the links at the foot, with the
    # blank lines at either end dropped.
    body=$(printf '%s\n' "$log" | awk -v want="## [$sec]" '
        index($0, want) == 1 { on = 1; found = 1; next }
        on && (/^## \[/ || /^\[[^]]*\]: /) { on = 0 }
        on { print }
        END { exit found ? 0 : 3 }') || refuse "CHANGELOG.md has no section \"## [$sec]\": write what changed before the tag (D150 item 5)"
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
    log=$(changelog) || refuse "changes/ could not be gathered (above): make check-records"
    printf '%s\n' "$log" | awk '
        /^## \[Unreleased\]/ { inu = 1; next }
        /^## \[/ { if (inu && !lines) { s = $0; sub(/^## \[/, "", s); sub(/\].*$/, "", s); print s; found = 1; exit } inu = 0 }
        /^\[[^]]*\]: / { inu = 0 }
        inu && /[^[:space:]]/ { lines = 1 }
        END { if (found) exit 0; if (lines) { print "Unreleased"; exit 0 } exit 3 }' ||
        refuse "CHANGELOG.md has nothing for a dry run: Unreleased is empty and no version is released below it"
    ;;
files)
    [ $# -eq 2 ] || usage
    dir=$2
    want=$(wanted)
    have=$(cd "$dir" && for f in *; do [ -e "$f" ] && printf '%s\n' "$f"; done | grep -vx SHA256SUMS | sort | xargs)
    [ "$have" = "$want" ] || refuse "the files are not the release's (D150 item 3, D181 item 2).
  Expected: $want
  Found:    $have"
    (cd "$dir" && sha256sum -- $want > SHA256SUMS && sha256sum -c --quiet SHA256SUMS)
    cat "$dir/SHA256SUMS"
    ;;
drafted)
    [ $# -eq 3 ] || usage
    dir=$2 got=$3
    # What GitHub holds, checked before the draft is published (D183 item 1): with immutable
    # releases on, a published release's files can never be put right (R169). <got> is the
    # folder the draft's files were downloaded into, and nothing else.
    want="$(wanted) SHA256SUMS"
    missing='' extra=''
    for f in $want; do [ -f "$got/$f" ] || missing="$missing $f"; done
    for h in $(cd "$got" && for g in * .[!.]*; do [ -e "$g" ] && printf '%s\n' "$g"; done | sort); do
        case " $want " in *" $h "*) ;; *) extra="$extra $h" ;; esac
    done
    [ -z "$missing" ] || refuse "the draft lacks a file the run uploaded (D183 item 1):$missing"
    [ -z "$extra" ] || refuse "the draft holds a file that is not the release's (D183 item 1):$extra"
    cmp -s "$dir/SHA256SUMS" "$got/SHA256SUMS" || refuse "the draft's SHA256SUMS is not byte for byte the one this run wrote (D183 item 1)"
    # Every file against the sums this run wrote before the upload, not the downloaded copy's.
    sums=$(cd "$dir" && pwd)/SHA256SUMS
    bad=$(cd "$got" && sha256sum -c "$sums" 2>/dev/null | sed -n 's/: FAILED.*$//p' | xargs)
    [ -z "$bad" ] || refuse "a file in the draft does not match its sum in this run's SHA256SUMS (D183 item 1): $bad"
    (cd "$got" && sha256sum -c --strict "$sums") || refuse "the draft's files could not all be checked against this run's SHA256SUMS"
    ;;
packed)
    [ $# -eq 2 ] || usage
    v=$(versions)
    # Exactly these files in the terminal's two downloads (issue 334), one a line, against the
    # listing on standard input. A folder (tar ends its name with /) is not a file.
    case $2 in
    tarball)
        part="the tarball"
        want=$(printf "pocket-instruments-$v-lin-x64/%s\n" CREDITS.md LICENSE THIRD-PARTY-LICENSES.txt pocket-instruments rust-std-COPYRIGHT.html stmlib-plaits-MIT.txt)
        ;;
    deb)
        part="the .deb"
        want=$(echo ./usr/bin/pocket-instruments && printf './usr/share/doc/pocket-instruments/%s\n' CREDITS.md LICENSE THIRD-PARTY-LICENSES.txt copyright rust-std-COPYRIGHT.html stmlib-plaits-MIT.txt)
        ;;
    deb-control)
        part="the .deb's control part"
        want=$(printf './%s\n' control md5sums)
        ;;
    *) usage ;;
    esac
    have=$(grep -v '/$' || true)
    extra=$(printf '%s\n' "$have" | grep -vxF -e "$want" | grep . | paste -sd ' ' -) || true
    missing=$(printf '%s\n' "$want" | grep -vxF -e "$have" | paste -sd ' ' -) || true
    [ -z "$extra" ] || refuse "$part holds a file it should not: $extra (docs/RELEASING.md, What a release holds)"
    [ -z "$missing" ] || refuse "$part lacks a file: $missing (docs/RELEASING.md, What a release holds)"
    echo "$part holds exactly its $(printf '%s\n' "$want" | wc -l) files"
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
