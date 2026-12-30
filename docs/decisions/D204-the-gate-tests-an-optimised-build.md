# D204 — The gate tests the core and the beat crate built with optimisation, its checks still on
**2026-12-30 · decided (Kenny) · changes how `make test` builds two crates' tests, not what they test · issue 211 · built in the same pull request (D196)**

The slowest step of the gate was `test-core`: the core's tests, built without optimisation. It
finished last, and the browsers waited for it. Over 24 passing runs in CI on 29 and 30 December 2026
it took a median 255 seconds (194 to 369) of a `make verify` of 381 (323 to 507).

Kenny, asked whether the gate may stop testing the unoptimised build of the core and the beat
crate: "Yes, I am happy with your recommended option. Let's just go and build it." And: "the gate
speed ... yes ... That was option A."

1. **`opt-level = 3` in the root workspace's `[profile.dev]`,** which `cargo test` uses. Nothing else
   in the profile changes, so debug assertions and overflow checks stay on: they are the profile's
   defaults, whatever the optimisation.
2. **What the gate still proves:** every test, with every overflow check and every `debug_assert!`
   (the core's guard on its silent voices, `docs/ENGINE.md` §11, among them), and the same report, weave and beat
   results from the Rust tests, C++ and the `.wasm`.
3. **What it no longer proves:** that a build without optimisation gives the same bits. Nothing
   shipped is built that way: the library, the `.wasm` files, the Rack plugin and the terminal
   program are release builds, and the release profile is not touched.
4. **To run the unoptimised build by hand,** when a fault is suspected in the compiler or a debugger
   needs it: `CARGO_PROFILE_DEV_OPT_LEVEL=0 cargo test -p pi-core`.

Measured on a 32-core laptop with other work running, `make test`, in seconds:

| | Before | After |
|---|---|---|
| 32 cores, from cold | 49.5 | 26.7 |
| 32 cores, again | 45.5 | 24.0 |
| 4 cores, from cold | 139.2 | 70.4 |
| 4 cores, again | 133.2 | 53.8 |
| The core's tests alone, running, 4 cores | 129.8 | 11.7 |

The reports, the weave's cells, the beat results, every `target/render-*.f32` and the four built
libraries are the same bytes before and after.

Not chosen: running the core's tests with `--release` (it drops both kinds of check); the same
setting for `term/` (its tests already run in its release profile).
