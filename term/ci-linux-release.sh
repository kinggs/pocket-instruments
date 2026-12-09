#!/bin/sh
# The terminal program for a release (D150 item 3), built inside CI's Ubuntu 16.04 image
# (rack/ci-linux.Dockerfile), so its glibc floor is that image's and it starts on distributions
# older than GitHub's Ubuntu. Run by .github/workflows/release.yml as root in a throwaway
# container, the repository mounted:
#
#   ci-linux-release.sh <tag> <commit>    writes target/release-term/pocket-instruments-<version>-lin-x64.tar.gz
#
# It builds the release binary and packs it with LICENSE, CREDITS.md, cpal's Apache-2.0 licence and
# THIRD-PARTY-LICENSES.txt; nothing more. The last is written before this runs, on the runner, by
# `make third-party` (cargo-about from term/Cargo.lock; issue 214): the image has no mise, and the
# file depends on the lock file alone, not on where it is written. Its tests run on a current Ubuntu with a real Node, by Kenny's choice
# (D154, departing from D150's "in the same image"): the workflow's terminal-test job runs
# `make term-test` there, and its terminal-check job checks this very binary from the tarball
# (glibc floor, ldd, --help, --version, and a start in a pseudo-terminal).
#
# SPDX-License-Identifier: MIT
set -eu
tag=$1
export PI_COMMIT=$2
here=$(cd "$(dirname "$0")" && pwd)
cd "$here/.."
. "$HOME/.cargo/env"
# A no-op when the image already holds the pinned Rust; the download if the pin has moved.
rustup toolchain install
libc=$(ldd --version | sed -n 1p)
echo "$libc"
rustc --version
pkg-config --modversion alsa | sed 's/^/ALSA headers: /'
case $libc in *" 2.23") ;; *) echo "ci-linux-release: glibc is not 2.23"; exit 1 ;; esac
version=$(sh .github/release.sh versions)
sh .github/release.sh tag "$tag" >/dev/null

PI_RELEASE_TAG=$tag make term
bin=term/target/release/pocket-instruments
floor=$(objdump -T "$bin" | grep -o 'GLIBC_[0-9.]*' | sort -u -V | tail -1)
echo "The binary asks glibc for at most $floor; $(stat -c %s "$bin") bytes"
"$bin" --version

name=pocket-instruments-$version-lin-x64
out=target/release-term
rm -rf -- target/release-term
mkdir -p "$out/$name"
[ -s target/THIRD-PARTY-LICENSES.txt ] || { echo "ci-linux-release: no target/THIRD-PARTY-LICENSES.txt (make third-party, before this)"; exit 1; }
cp "$bin" LICENSE CREDITS.md target/THIRD-PARTY-LICENSES.txt "$out/$name/"
cpal=$(cargo metadata --manifest-path term/Cargo.toml --locked --format-version 1 |
    grep -o '"manifest_path":"[^"]*/cpal-[0-9.]*/Cargo.toml"' | sed 's/^"manifest_path":"//; s|/Cargo.toml"$||')
[ -f "$cpal/LICENSE" ] || { echo "ci-linux-release: no LICENSE in cpal's source ($cpal)"; exit 1; }
cp "$cpal/LICENSE" "$out/$name/cpal-LICENSE-Apache-2.0.txt"
# Owner and order fixed, so the listing says nothing of the machine that packed it.
tar --sort=name --owner=0 --group=0 --numeric-owner -C "$out" -czf "$out/$name.tar.gz" "$name"
echo "GLIBC_FLOOR=$floor" > "$out/glibc-floor.txt"
ls -l "$out"
tar -tzvf "$out/$name.tar.gz"
