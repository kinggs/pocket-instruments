#!/bin/sh
# The terminal program as a .deb for Ubuntu and Debian (D181 item 2, issue 276), made from the
# release's tarball, so it holds the very binary the tarball holds: nothing is compiled here.
# Run by .github/workflows/release.yml on the runner, after term/ci-linux-release.sh:
#
#   deb.sh <pocket-instruments-<version>-lin-x64.tar.gz> <out-dir> <tag>
#                                   writes <out-dir>/pocket-instruments_<version>_amd64.deb
#
# The package's Version is the tag's, in Debian's form (`release.sh debversion`, Kenny's ruling on
# issue 285): v2.0.0-alpha.3 gives 2.0.0~alpha.3, which apt sorts after alpha.2 and before
# 2.0.0, so a newer test build installs over an older one. The file name keeps the one version
# without the suffix, as every other file of the release does (docs/RELEASING.md) and as
# `release.sh files` lists it; apt reads the version from the package, not the name, and the
# name holds no ~ for GitHub to rewrite.
#
# What it holds: /usr/bin/pocket-instruments, and in /usr/share/doc/pocket-instruments/ the
# tarball's other files (LICENSE, CREDITS.md, THIRD-PARTY-LICENSES.txt and D208's two notices), with
# Debian's `copyright` (its machine-readable form: the MIT licence, pointing at the others).
# Not held: a Debian changelog, a manual page. Built with dpkg-deb, Debian's own tool, which
# GitHub's Ubuntu has: no tool to install. xz, not Ubuntu's default zstd, which older dpkg
# cannot read. `depends` is ALSA's library under its name before and after the 64-bit time
# rename (libasound2t64 on Ubuntu 24.04 and Debian 13 onwards, libasound2 before); the release
# workflow installs it on Ubuntu and on Debian stable from nothing.
#
# SPDX-License-Identifier: MIT
set -eu
[ $# -eq 3 ] || { echo "usage: deb.sh <tarball> <out-dir> <tag>" >&2; exit 2; }
tarball=$1 out=$2 tag=$3
root=$(cd "$(dirname "$0")/.." && pwd)
version=$(sh "$root/.github/release.sh" versions)
debversion=$(sh "$root/.github/release.sh" debversion "$tag")
name=pocket-instruments-$version-lin-x64
[ "$(basename "$tarball")" = "$name.tar.gz" ] || { echo "deb: $tarball is not $name.tar.gz" >&2; exit 1; }
command -v dpkg-deb > /dev/null || { echo "deb: no dpkg-deb (Debian's dpkg) on this machine" >&2; exit 1; }

work=$(mktemp -d)
trap 'rm -rf -- "${work:?}"' EXIT
tar -xzf "$tarball" -C "$work"
src=$work/$name
pkg=$work/pkg
doc=$pkg/usr/share/doc/pocket-instruments
mkdir -p "$pkg/DEBIAN" "$pkg/usr/bin" "$doc"
cp "$src/pocket-instruments" "$pkg/usr/bin/"
chmod 0755 "$pkg/usr/bin/pocket-instruments"
for f in LICENSE CREDITS.md THIRD-PARTY-LICENSES.txt rust-std-COPYRIGHT.html stmlib-plaits-MIT.txt; do
    [ -s "$src/$f" ] || { echo "deb: the tarball has no $f" >&2; exit 1; }
    cp "$src/$f" "$doc/"
done

# The maintainer as rack/plugin.json names the author; the homepage its source.
json() { sed -n "s/^  \"$1\": \"\\([^\"]*\\)\",*\$/\\1/p" "$root/rack/plugin.json"; }
maintainer="$(json author) <$(json authorEmail)>"
homepage=$(json sourceUrl)
holder=$(sed -n 's/^Copyright (c) //p' "$src/LICENSE")
[ -n "$holder" ] && [ -n "$(json authorEmail)" ] && [ -n "$homepage" ] || { echo "deb: no copyright holder, author's email or source URL" >&2; exit 1; }

# Debian's copyright file, in its machine-readable form (copyright-format 1.0). Expat is that
# form's name for the MIT licence; its text is LICENSE's, from the line after the holder's.
{
    echo "Format: https://www.debian.org/doc/packaging-manuals/copyright-format/1.0/"
    echo "Upstream-Name: pocket-instruments"
    echo "Upstream-Contact: $maintainer"
    echo "Source: $homepage"
    echo "Comment: The program links Rust libraries into itself. Each one's licence, with its full"
    echo " text, is in /usr/share/doc/pocket-instruments/THIRD-PARTY-LICENSES.txt; the Rust"
    echo " standard library's notices are in rust-std-COPYRIGHT.html and stmlib's in"
    echo " stmlib-plaits-MIT.txt, beside it. Credits: CREDITS.md."
    echo
    echo "Files: *"
    echo "Copyright: $holder"
    echo "License: Expat"
    sed '1,/^Copyright (c) /d' "$src/LICENSE" | sed -e '/[^[:space:]]/,$!d' | sed 's/^[[:space:]]*$/./; s/^/ /'
} > "$doc/copyright"
chmod 0644 "$doc"/*

size=$(du -sk "$pkg/usr" | cut -f1)
cat > "$pkg/DEBIAN/control" <<EOF
Package: pocket-instruments
Version: $debversion
Architecture: amd64
Maintainer: $maintainer
Installed-Size: $size
Depends: libasound2t64 | libasound2
Section: sound
Priority: optional
Homepage: $homepage
Description: small instruments, played in a terminal
 Pocket Instruments' terminal program. One instrument so far: Rhythm, a
 sixteen-step drum machine. It plays through ALSA.
EOF
(cd "$pkg" && find usr -type f | LC_ALL=C sort | xargs md5sum > DEBIAN/md5sums)
chmod -R go-w "$pkg"

mkdir -p "$out"
deb=$out/pocket-instruments_${version}_amd64.deb
dpkg-deb --root-owner-group -Zxz --build "$pkg" "$deb"
dpkg-deb --info "$deb"
dpkg-deb --contents "$deb"
