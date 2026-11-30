#!/bin/sh
# The terminal program for a release (D150 item 3), built and checked inside CI's Ubuntu 16.04
# image (rack/ci-linux.Dockerfile), so its glibc floor is that image's and it starts on
# distributions older than GitHub's Ubuntu. Run by .github/workflows/release.yml as root in a
# throwaway container, the repository mounted:
#
#   ci-linux-release.sh <tag> <commit>    writes target/release-term/pocket-instruments-<version>-lin-x64.tar.gz
#
# It runs `make term-test` first (the fixtures through the terminal's own key path, against
# the core's report made here), then builds the release binary, then packs it with LICENSE,
# CREDITS.md and cpal's Apache-2.0 licence. The workflow then checks the tarball on a current
# Ubuntu: what it links (ldd) and that --help exits 0.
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

# term/tests/link.rs holds the terminal's links to the page's by running Node twice: `node
# harness/links.mjs` (the page's links) and `node beat/beat.mjs pack <the page's "case amen"
# link>` (the page's codec reading it back). Node is not in this image, and none current runs
# on glibc 2.23, so the workflow runs those two commands on the runner first, on the committed
# web/pi_beat.wasm (target/page-links.txt, target/page-pack-amen.txt), and here a stand-in
# named node answers exactly those two calls with those bytes. Any other use of node fails, and
# so does the test if the terminal's link is not the page's.
if ! command -v node >/dev/null; then
    links="$PWD/target/page-links.txt" pack="$PWD/target/page-pack-amen.txt"
    [ -s "$links" ] && [ -s "$pack" ] || { echo "ci-linux-release: no Node here, and not the page's links made outside"; exit 1; }
    amen=$(sed -n 's/^case amen \([^ ]*\)$/\1/p' "$links")
    [ -n "$amen" ] || { echo "ci-linux-release: no \"case amen\" link in target/page-links.txt"; exit 1; }
    mkdir -p /tmp/pi-node
    cat > /tmp/pi-node/node <<EOF
#!/bin/sh
case "\$1" in
*/harness/links.mjs) [ \$# -eq 1 ] && exec cat "$links" ;;
*/beat/beat.mjs) [ \$# -eq 3 ] && [ "\$2" = pack ] && [ "\$3" = "$amen" ] && exec cat "$pack" ;;
esac
echo "node: not in this image; only two answers made on the runner are here (term/ci-linux-release.sh)" >&2
exit 127
EOF
    chmod +x /tmp/pi-node/node
    export PATH="/tmp/pi-node:$PATH"
    echo "Node: two answers from the runner's Node, $(wc -l < "$links") page links and the Amen's pack"
fi

# make term-test compares against the core's own report, which `make test` writes; here the
# core's tests write it alone (the rest of `make test` needs a C++17 compiler and Node).
make build
PI_REPORT="$PWD/target/report-rust.txt" cargo test -p pi-core --locked -q
make term-test

PI_RELEASE_TAG=$tag make term
bin=term/target/release/pocket-instruments
floor=$(objdump -T "$bin" | grep -o 'GLIBC_[0-9.]*' | sort -u -V | tail -1)
echo "The binary asks glibc for at most $floor; $(stat -c %s "$bin") bytes"
"$bin" --version

name=pocket-instruments-$version-lin-x64
out=target/release-term
rm -rf -- target/release-term
mkdir -p "$out/$name"
cp "$bin" LICENSE CREDITS.md "$out/$name/"
cpal=$(cargo metadata --manifest-path term/Cargo.toml --locked --format-version 1 |
    grep -o '"manifest_path":"[^"]*/cpal-[0-9.]*/Cargo.toml"' | sed 's/^"manifest_path":"//; s|/Cargo.toml"$||')
[ -f "$cpal/LICENSE" ] || { echo "ci-linux-release: no LICENSE in cpal's source ($cpal)"; exit 1; }
cp "$cpal/LICENSE" "$out/$name/cpal-LICENSE-Apache-2.0.txt"
# Owner and order fixed, so the listing says nothing of the machine that packed it.
tar --sort=name --owner=0 --group=0 --numeric-owner -C "$out" -czf "$out/$name.tar.gz" "$name"
echo "GLIBC_FLOOR=$floor" > "$out/glibc-floor.txt"
ls -l "$out"
tar -tzvf "$out/$name.tar.gz"
