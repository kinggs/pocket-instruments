#!/bin/sh
# The minimum Rust version each crate writes as `rust-version` (issue 214; D162 item 2, D163 item 2),
# proven: each crate built and tested on exactly that Rust, as `make test` builds and tests it on
# the development pin. Run by .github/workflows/msrv.yml; by hand it downloads two toolchains.
#
#   sh harness/msrv.sh        exit 0 when all three pass on their own rust-version
#
# The toolchain's own folder goes first on the PATH, not `cargo +<version>`: a shell where mise's
# shims come before rustup's would run the pinned Rust and prove nothing. The terminal's build
# script calls cargo again for the core and the beat crate ($CARGO), on the same Rust.
#
# SPDX-License-Identifier: MIT
set -eu
root=$(cd "$(dirname "$0")/.." && pwd)
cd "$root"
target=${MSRV_TARGET_DIR:-$root/target/msrv}

msrv() { sed -n 's/^rust-version = "\(.*\)"$/\1/p' "$1"; }

# on <version> <command...>: runs it on that Rust alone.
on() {
    # "1.88" means 1.88.0 to Cargo: the first release, not rustup's newest 1.88.x.
    v=$1
    case $v in *.*.*) ;; *) v=$v.0 ;; esac
    shift
    # Restored from the cache, it is used as it is: no network.
    rustup which --toolchain "$v" cargo >/dev/null 2>&1 || rustup toolchain install "$v" --profile minimal --no-self-update >/dev/null
    bin=$(dirname "$(rustup which --toolchain "$v" cargo)")
    got=$(PATH="$bin:$PATH" rustc --version | cut -d' ' -f2)
    [ "$got" = "$v" ] || { echo "msrv: asked for Rust $v, ran $got"; exit 1; }
    echo "== Rust $got: $*"
    PATH="$bin:$PATH" "$@"
}

for c in core beat term; do
    [ -n "$(msrv $c/Cargo.toml)" ] || { echo "msrv: $c/Cargo.toml has no rust-version"; exit 1; }
done

# One package at a time, as the Makefile's tests run them (two panic handlers otherwise).
on "$(msrv core/Cargo.toml)" cargo test --locked -q -p pi-core --target-dir "$target/core"
on "$(msrv beat/Cargo.toml)" cargo test --locked -q -p pi-beat --target-dir "$target/beat"
# The release profile, as a player's build and the release's are made.
on "$(msrv term/Cargo.toml)" cargo test --release --locked -q --manifest-path term/Cargo.toml --target-dir "$target/term"
echo "msrv: pi-core on $(msrv core/Cargo.toml), pi-beat on $(msrv beat/Cargo.toml), the terminal program on $(msrv term/Cargo.toml): built and tested"
