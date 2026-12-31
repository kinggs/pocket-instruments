# Pocket Instruments. `make build` is P1's one command; `make test` is P2.
# CI runs `make verify` on every push to main and every pull request (.github/workflows/test.yml), but
# `make verify-documents` on one that changes documents alone (D210).

NATIVE := target/release/libpi_core.a
WASM   := target/wasm32-unknown-unknown/release/pi_core.wasm
# The beat file's reader and writer (docs/BEAT.md, D134): a crate beside the core, its own static
# library and .wasm. The C ABI is beat/include/pi_beat.h.
BEAT_NATIVE := target/release/libpi_beat.a
BEAT_WASM   := target/wasm32-unknown-unknown/release/pi_beat.wasm
REPORT := $(CURDIR)/target/report
# The beat cases (core/src/tests/beat.rs writes them) and each host's results, compared.
BEAT   := $(CURDIR)/target/beat
# The weave's cells for fixtures/weave-views.txt, written by each harness and compared (§16).
WEAVE  := $(CURDIR)/target/weave
CXX    ?= c++
# The tools the gates call by one name, linked from wherever this machine keeps them
# (harness/tools.sh says which and why): `make verify` is to run on any machine that has them.
TOOLS := $(CURDIR)/target/tools
export PATH := $(TOOLS):$(PATH)
# rack/test/jacks.cpp is built with the plugin's own maths flags (rack/math.mk) and Rack's CPU.
include rack/math.mk
RACK_ARCH := $(if $(filter x86_64,$(shell uname -m)),-march=nehalem,-march=armv8-a+fp+simd)

.PHONY: build test check-toolchain check-formatters check-p1 check-beat check-release check-records check-showcase open-questions changelog clean rack-lib race targets web p4 listen hear play bench pairs fuzz term term-test term-pictures \
  verify verify-and-fix verify-documents fix fmt fmt-check lint-core lint-beat lint-term lint-js lint-deps lint-workflows check-lint-tools third-party check-deps-tools check-web harness-cpp test-core test-beat-crate test-cpp test-cpp-beat test-node \
  test-node-beat test-beat-cmd test-jacks test-renders test-wasm cmp-reports cmp-weave cmp-beat test-term \
  play-all play-chromium play-firefox play-hit play-install play-measure tools

# Every native library starts each function on a 64-byte line (Session 29, LEARNINGS.md).
# Unpinned, where pi_process happened to land moved the bench by up to 3 ns a frame between
# builds whose differences never ran; pinned, three such builds read within 0.5 ns, and the
# pin cost nothing measured. Given after `--`, so it reaches our crate alone and survives
# rack-lib's RUSTFLAGS. Not the .wasm: WebAssembly has no addresses to align.
ALIGN := -C llvm-args=-align-all-functions=6

# Both targets from one crate, one crate type each: a static library for Rack and the C++
# harness, a bare module for the browser and Node.
build: check-toolchain
	$(STEP) start $@
	cargo rustc -p pi-core --release --locked --crate-type staticlib -- $(ALIGN)
	cargo rustc -p pi-core --release --locked --target wasm32-unknown-unknown --crate-type cdylib
	cargo rustc -p pi-beat --release --locked --crate-type staticlib
	cargo rustc -p pi-beat --release --locked --target wasm32-unknown-unknown --crate-type cdylib
	$(STEP) done $@

# The static library for one Rack target, with Rack's own CPU flags (R16; the SDK's
# compile.mk: -march=nehalem on x64, plain armv8-a on arm64, macOS 10.9 as the floor).
# `make rack-lib T=<rust triple>`. rack/Makefile calls this before it links. It lands in
# target/<triple>/release, apart from the host build above, so the two never rebuild each other.
T ?= x86_64-unknown-linux-gnu
RACK_RUSTFLAGS_x86_64  := -C target-cpu=nehalem
RACK_RUSTFLAGS_aarch64 := -C target-cpu=generic
rack-lib: check-toolchain
	@rustup target list --installed | grep -qx $(T) || rustup target add $(T)
	RUSTFLAGS="$(RACK_RUSTFLAGS_$(firstword $(subst -, ,$(T))))" MACOSX_DEPLOYMENT_TARGET=10.9 \
	  cargo rustc -p pi-core --release --locked --target $(T) --crate-type staticlib -- $(ALIGN)
	RUSTFLAGS="$(RACK_RUSTFLAGS_$(firstword $(subst -, ,$(T))))" MACOSX_DEPLOYMENT_TARGET=10.9 \
	  cargo rustc -p pi-beat --release --locked --target $(T) --crate-type staticlib

# P5, the local half: the library for all four Rack targets from this machine, each checked
# against R16 (harness/targets.sh). A staticlib needs no linker and no SDK, only rustup's
# copy of each target's core library, so this runs anywhere `make build` does. Not part of
# `make test`: the first run downloads three targets.
RACK_TARGETS := x86_64-unknown-linux-gnu x86_64-pc-windows-gnu x86_64-apple-darwin aarch64-apple-darwin
targets:
	@for t in $(RACK_TARGETS); do \
	  $(MAKE) --no-print-directory rack-lib T=$$t >/dev/null 2>&1 || { echo "P5 $$t: did not build"; exit 1; }; \
	  sh harness/targets.sh $$t $(CURDIR)/target/$$t/release/libpi_core.a || exit 1; \
	done

# The same fixtures through the core three ways. Each harness also writes every trace it
# produced to a report; the three reports must be the same bytes.
# Then every voice: each harness/render-*.json scenario rendered by the C++ harness on the
# static library and by Node on the .wasm, each pair held to the same bytes by
# harness/compare.mjs (--same: the rule D44 and D46 set, stricter than P7's -80 dB bar).
SCENARIOS := $(patsubst harness/render-%.json,%,$(wildcard harness/render-*.json))
# A scenario that names "layouts" (render-both.json, §15) is also rendered at 16 and 17
# channels, each harness holding the three to each other; here each is held to its pair.
LAYOUTS := $(patsubst harness/render-%.json,%,$(shell grep -l '"layouts"' harness/render-*.json))
# A scenario that names "loops" (render-loop.json, §19) is also rendered in the loop layouts,
# 18 and 50 channels, which are read as well as written: each harness gives them the same inputs.
LOOPS := $(patsubst harness/render-%.json,%,$(shell grep -l '"loops"' harness/render-*.json))
# `node --test beat/` is the agent's command (docs/BEAT.md, D140; issue 163): check on every
# .beat, the refusals and the exit codes, the bank rendered from the committed and the built
# .wasm alike, the worked example against the harness's render and trace, the grids worked by
# hand, pack giving the bank back. About 5 seconds.
#
# Issue 211: the same commands, split into steps that `make -j` runs side by side, each timed
# (harness/step.sh), with the reports compared once every host has written its own. `make test`
# runs them on every core (JOBS), output kept whole a step (--output-sync). What each step reads
# decides what it waits for: the C++ and Node runs of the beat cases wait for the Rust tests,
# which write the cases; race waits for the Node report; the terminal's compares to Rust's.
JOBS ?= $(shell nproc 2>/dev/null || echo 4)
STEP := @sh harness/step.sh
SYNC := --no-print-directory -j$(JOBS) --output-sync=target
# Every harness/*.test.mjs, as `node --test harness/` ran them: beat.test.mjs alone needs the
# beat cases, so it runs after the Rust tests and the rest do not wait.
NODE_TESTS := $(filter-out harness/beat.test.mjs,$(wildcard harness/*.test.mjs))
# Every step of `make test`. The comparisons (cmp-*) need what they compare.
TEST_STEPS := fmt-check lint-core lint-beat lint-term lint-js lint-deps lint-workflows check-p1 check-beat check-release check-records check-showcase test-core test-beat-crate test-cpp test-cpp-beat \
  test-node test-node-beat test-beat-cmd test-jacks test-renders test-wasm cmp-reports cmp-weave cmp-beat test-term term-test race

test:
	$(STEP) reset
	@$(MAKE) $(SYNC) $(TEST_STEPS)
	$(STEP) table

# The two speeds of gate (issue 211). `make verify-and-fix` while working: it fixes what it can (fix), then runs
# only what the change touches (harness/changed.sh asks git), with no browser, no sound and no
# network. `make verify` once before a pull request: everything `make test` and `make play` run,
# nothing fixed. CI runs it too, browsers included (since 2026-12-02; harness/tools.sh finds them),
# except for a pull request that changes documents alone (D210). A pull request pastes its banner. Wait for either to finish before going on.
BASE ?= origin/main
verify:
	$(STEP) reset
	@$(MAKE) --no-print-directory check-toolchain
	@$(MAKE) $(SYNC) $(TEST_STEPS)
	@$(MAKE) --no-print-directory play-all
	$(STEP) table
	$(STEP) banner "make verify: all checks passed ($(words $(TEST_STEPS)) steps of make test, $(words $(PLAY_STEPS)) of make play)"

# What each area of the repository runs on the fast path. "all" is every area: a change to the
# Makefile, Cargo's files, the pins, CI, or a path harness/changed.sh does not name. The core and
# the beat crate run the terminal's tests too: the terminal links both (a fault planted in the
# core's default tempo also fails term/tests/bank.rs, issue 211's proof), and they run beside
# test-core. Since D204 they take longer than it, so they cost a few seconds of wall time.
FAST_core    := lint-core lint-js check-p1 test-core test-cpp test-node cmp-reports cmp-weave test-cpp-beat test-node-beat cmp-beat test-renders test-jacks test-wasm term-test
FAST_beat    := lint-beat lint-js check-beat test-beat-crate test-beat-cmd test-core test-cpp-beat test-node-beat cmp-beat test-wasm term-test
FAST_term    := lint-term lint-deps term-test
FAST_web     := lint-js check-web test-wasm
FAST_release := check-release
FAST_records := check-records lint-js
FAST_jacks   := test-jacks
# The workflow lint (issue 291): harness/changed.sh puts a workflow or dependabot.yml in "all".
FAST_workflows := lint-workflows
# A change to documents alone (D210; harness/changed.sh says which files those are): the two steps
# that read them. CI's short path too (`make verify-documents`, .github/workflows/test.yml).
FAST_documents := check-records check-release
FAST_all     := $(sort $(FAST_core) $(FAST_beat) $(FAST_term) $(FAST_web) $(FAST_release) $(FAST_records) $(FAST_jacks) $(FAST_workflows))
verify-and-fix:
	$(STEP) reset
	@$(MAKE) --no-print-directory check-toolchain fmt fix
	@areas="$$(sh harness/changed.sh $(BASE))"; \
	echo "The change against $(BASE) touches: $$areas"; \
	steps=""; for a in $$areas; do case $$a in \
	  core) steps="$$steps $(FAST_core)";; beat) steps="$$steps $(FAST_beat)";; term) steps="$$steps $(FAST_term)";; \
	  web) steps="$$steps $(FAST_web)";; release) steps="$$steps $(FAST_release)";; records) steps="$$steps $(FAST_records)";; jacks) steps="$$steps $(FAST_jacks)";; \
	  documents) steps="$(FAST_documents)";; all) steps="$(FAST_all)";; none) ;; esac; done; \
	if [ -n "$$steps" ]; then $(MAKE) $(SYNC) $$steps || { echo "❌ make verify-and-fix: a step failed (above). Fix it, then run make verify-and-fix again."; exit 1; }; fi; \
	sh harness/step.sh table; \
	case " $$areas " in *" web "*|*" all "*) web=" web/ was only parsed (web/syntax.mjs): the page runs only in make verify.";; *) web="";; esac; \
	sh harness/step.sh banner "make verify-and-fix: fast path passed ($$areas)"; \
	echo "  Not run: the browsers, race, the format check (fmt has just made it pass) and whatever the change does not touch.$$web Before a pull request: make verify."

# CI on a pull request that changes documents alone (D210). It needs Node and git, not Rust.
verify-documents:
	$(STEP) reset
	@$(MAKE) $(SYNC) $(FAST_documents)
	$(STEP) table
	$(STEP) banner "make verify-documents: the records and the release's words passed. Not run, as no document reaches them: every other step of make verify"

check-web:
	$(STEP) start $@
	node web/syntax.mjs
	$(STEP) done $@

# The fast path's two repairs, made for you and said, so the change is committed: `fmt` lays
# the Rust out as rustfmt.toml says (issue 219), and `fix` copies a stale .wasm into web/, the
# repair `make test` names (`make web`).
fix: build
	$(STEP) start $@
	@for p in "$(WASM) web/pi_core.wasm" "$(BEAT_WASM) web/pi_beat.wasm"; do set -- $$p; \
	  cmp -s $$1 $$2 || { cp $$1 $$2; echo "fixed: $$2 is now the .wasm just built (make web): commit it"; }; done
	$(STEP) done $@

# Formatted by rustfmt (both workspaces; issue 219), Biome (the JavaScript and CSS) and clang-format
# (the C and C++; issue 221). `fmt` rewrites and names each file it changed; `fmt-check` changes
# nothing and fails on any file a formatter would change. Under a second each. What each tool
# lays out, and what it leaves alone, is in rustfmt.toml, biome.jsonc, .clang-format and
# .clang-format-ignore. The versions are mise.toml's (`make check-formatters`).
CPP_SOURCES = $(shell git ls-files '*.c' '*.cpp' '*.h' '*.hpp')
BIOME_UNFORMATTED = biome format --colors=off --reporter=github . 2>/dev/null | sed -n 's|^::error title=format,file=$(CURDIR)/\([^,]*\),.*|\1|p' | sort -u
CPP_UNFORMATTED = clang-format --dry-run $(CPP_SOURCES) 2>&1 | sed -n 's|^\([^:]*\):[0-9]*:[0-9]*: warning: code should be clang-formatted.*|\1|p' | sort -u
FIXED = sed 's|^$(CURDIR)/||; s|^|fixed: formatted |; s|$$|: commit it|'
# Biome failed for another reason than an unformatted file: what the failing run said, and its status.
BIOME_FAILED = printf '%s\n' "$$said"; echo "$@: biome format failed with exit status $$s and named no unformatted file; what it said is above"; exit 1
fmt: check-formatters
	$(STEP) start $@
	@for m in Cargo.toml term/Cargo.toml; do out=$$(cargo fmt --manifest-path $$m --all -- -l) || exit 1; \
	  [ -z "$$out" ] || echo "$$out" | $(FIXED); done
	@out=$$($(BIOME_UNFORMATTED)); said=$$(biome format --colors=off --write . 2>&1) || { s=$$?; $(BIOME_FAILED); }; \
	  [ -z "$$out" ] || echo "$$out" | $(FIXED)
	@out=$$($(CPP_UNFORMATTED)); [ -z "$$out" ] || { clang-format -i $$out && echo "$$out" | $(FIXED); }
	$(STEP) done $@

FMT_FAIL = { echo "fmt-check: the files above are not as $$tool lays them out: run make verify-and-fix, which formats them, and commit"; exit 1; }
fmt-check: check-formatters
	$(STEP) start $@
	@tool=rustfmt; for m in Cargo.toml term/Cargo.toml; do cargo fmt --manifest-path $$m --all --check >/dev/null || { \
	  cargo fmt --manifest-path $$m --all -- --check -l | sed 's|^$(CURDIR)/||; s|^|not formatted: |'; $(FMT_FAIL); }; done
	@tool=Biome; said=$$(biome format --colors=off . 2>&1) || { s=$$?; out=$$($(BIOME_UNFORMATTED)); \
	  [ -n "$$out" ] || { $(BIOME_FAILED); }; echo "$$out" | sed 's|^|not formatted: |'; $(FMT_FAIL); }
	@tool=clang-format; clang-format --dry-run -Werror $(CPP_SOURCES) 2>/dev/null || { $(CPP_UNFORMATTED) | sed 's|^|not formatted: |'; $(FMT_FAIL); }
	$(STEP) done $@

# Linted by Biome's recommended rules, warnings denied (issue 221): every .js, .mjs and .css file,
# about 30 ms. A rule a file allows is allowed in that file, with its reason (web/rhythm.css).
lint-js: check-formatters
	$(STEP) start $@
	biome lint --colors=off --error-on-warnings --diagnostic-level=warn . || { echo "$@: Biome's finding above. Fix it; where the fix would change what the page does or measures, allow the rule there with its reason (CONTRIBUTING.md)"; exit 1; }
	$(STEP) done $@

# The workflow files and Dependabot's (.github/), linted by actionlint (with shellcheck on each
# `run:` script) and zizmor, each at its defaults and mise.toml's version, any finding failing
# (issue 291). zizmor runs offline: no token, no network. A finding is fixed in the workflow, or
# ignored once where it is, with its reason (CONTRIBUTING.md). About a second.
LINT_TOOLS := actionlint zizmor shellcheck
check-lint-tools: tools
	@for t in $(LINT_TOOLS); do want="$$(sed -n "s/^$$t = \"\(.*\)\"/\1/p" mise.toml)"; \
	  got="$$($$t --version 2>/dev/null | sed -n '1s/^\([0-9][0-9.]*\)$$/\1/p; s/^zizmor //p; s/^version: //p')"; \
	  [ "$$want" = "$$got" ] || { echo "mise.toml pins $$t $$want but $$t is $${got:-missing} (run: mise install)"; exit 1; }; done

LINT_WORKFLOWS_FAIL = { echo "$@: $$tool's finding above. Fix it in the workflow; where the fix is not a hardening, ignore it there once with its reason (CONTRIBUTING.md)"; exit 1; }
lint-workflows: check-lint-tools
	$(STEP) start $@
	@tool=actionlint; actionlint -no-color || $(LINT_WORKFLOWS_FAIL)
	@tool=zizmor; zizmor --offline --no-progress --color=never --quiet . || $(LINT_WORKFLOWS_FAIL)
	$(STEP) done $@

# Linted by Clippy, its default lints with warnings denied, one package a step (issue 219). The
# lints a package allows, and why, are in its workspace's Cargo.toml. Each has its own target
# folder, so it never waits on the build's lock and runs beside the tests. One package at a time,
# as `cargo test -p` runs them: a `--workspace` run joins pi-beat's features and the core's tests
# meet two panic handlers. The terminal links the built libraries, so it waits for the build.
CLIPPY := cargo clippy --locked --all-targets
CLIPPY_FAIL = { echo "$@: Clippy's finding above. Fix it; where the fix could move a number the engine computes, allow the lint there with its reason (CONTRIBUTING.md)"; exit 1; }
lint-core:
	$(STEP) start $@
	CARGO_TARGET_DIR=$(CURDIR)/target/clippy/root $(CLIPPY) -p pi-core -q -- -D warnings || $(CLIPPY_FAIL)
	$(STEP) done $@

lint-beat:
	$(STEP) start $@
	CARGO_TARGET_DIR=$(CURDIR)/target/clippy/root-beat $(CLIPPY) -p pi-beat -q -- -D warnings || $(CLIPPY_FAIL)
	$(STEP) done $@

lint-term: build
	$(STEP) start $@
	CARGO_TARGET_DIR=$(CURDIR)/target/clippy/term $(TERM_CARGO) clippy --locked --all-targets --manifest-path term/Cargo.toml -q -- -D warnings || $(CLIPPY_FAIL)
	$(STEP) done $@

# The terminal program's dependency licences (issue 214; D162 item 1, D163 item 2). Every package
# term/Cargo.lock links on the release's target (x86_64-unknown-linux-gnu) is under a licence
# term/deny.toml allows by name, or this fails; then cargo-about writes the third-party licence
# file the release tarball carries, which fails on a licence term/about.toml does not accept. Both
# read only what is on disk (--frozen): the network is used by `cargo fetch` alone, and only on a
# machine that has not yet downloaded term/'s packages, which the terminal's build downloads anyway.
# Under a second once fetched.
check-deps-tools: tools
	@for t in cargo-deny cargo-about; do command -v $$t >/dev/null || { echo "mise.toml pins $$t but it is not on the PATH (run: mise install)"; exit 1; }; done

THIRD_PARTY := $(CURDIR)/target/THIRD-PARTY-LICENSES.txt
lint-deps: check-deps-tools
	$(STEP) start $@
	@cargo fetch --locked --manifest-path term/Cargo.toml -q
	cargo deny --manifest-path term/Cargo.toml --config term/deny.toml --frozen check licenses || { echo "$@: a package above is under a licence term/deny.toml does not allow. Allowing one is a ruling (term/deny.toml says whose): never add one to pass"; exit 1; }
	@$(WRITE_THIRD_PARTY)
	node --test term/notices.test.mjs
	$(STEP) done $@

# THIRD-PARTY-LICENSES.txt for the release tarball (term/ci-linux-release.sh packs it): written by
# cargo-about from term/Cargo.lock, with term/about.toml and the templates in term/about/ (about.hbs,
# and dasp_sample_mit.hbs, which it includes). Never edited by hand, and not kept in the repository.
# lint-deps runs the same lines, not `$(MAKE) third-party`: a second make would run `tools` again,
# which relinks the formatters while fmt-check runs beside it (pull request 275's first CI run).
# Then no linked package may ship a NOTICE file that the licence file does not carry (issue 334).
WRITE_THIRD_PARTY = mkdir -p $(dir $(THIRD_PARTY)) && \
  cargo fetch --locked --manifest-path term/Cargo.toml -q && \
  cargo about generate --frozen --fail -m term/Cargo.toml -c term/about.toml --name about term/about -o $(THIRD_PARTY) && \
  { [ -s $(THIRD_PARTY) ] || { echo "third-party: cargo-about wrote nothing"; exit 1; }; } && \
  echo "third-party: $(THIRD_PARTY:$(CURDIR)/%=%), $$(grep -c '^- ' $(THIRD_PARTY)) lines naming a licence or a package" && \
  node term/notices.mjs $(THIRD_PARTY)
third-party: check-deps-tools
	@$(WRITE_THIRD_PARTY)

# The core's own tests write the Rust report, the weave's cells, the beat's results and the cases
# every host runs again (target/beat-cases.txt).
test-core: build
	$(STEP) start $@
	PI_REPORT=$(REPORT)-rust.txt PI_WEAVE=$(WEAVE)-rust.txt PI_BEAT=$(BEAT)-rust.txt cargo test -p pi-core --locked -q
	$(STEP) done $@

test-beat-crate: build
	$(STEP) start $@
	cargo test -p pi-beat --locked -q
	$(STEP) done $@

harness-cpp: build
	$(STEP) start $@
	$(CXX) -std=c++17 -O2 -Wall -Wextra -Werror -Icore/include -Ibeat/include harness/harness.cpp $(NATIVE) $(BEAT_NATIVE) -o target/harness
	$(STEP) done $@

test-cpp: harness-cpp
	$(STEP) start $@
	target/harness fixtures $(REPORT)-cpp.txt
	target/harness --weave fixtures/weave-views.txt $(WEAVE)-cpp.txt
	$(STEP) done $@

test-cpp-beat: harness-cpp test-core
	$(STEP) start $@
	target/harness --beat $(BEAT)-cases.txt $(BEAT)-cpp.txt
	$(STEP) done $@

test-node: build
	$(STEP) start $@
	PI_REQUIRE_WASM=1 PI_REPORT=$(REPORT)-node.txt PI_WEAVE=$(WEAVE)-node.txt PI_RENDER=$(CURDIR)/target/render-node \
	  node --test $(NODE_TESTS)
	$(STEP) done $@

test-node-beat: build test-core
	$(STEP) start $@
	PI_REQUIRE_WASM=1 PI_BEAT=$(BEAT)-node.txt PI_BEAT_CASES=$(BEAT)-cases.txt node --test harness/beat.test.mjs
	$(STEP) done $@

test-beat-cmd: build
	$(STEP) start $@
	node --test $(wildcard beat/*.test.mjs)
	$(STEP) done $@

test-jacks: build
	$(STEP) start $@
	$(CXX) -std=c++11 $(RACK_MATH) $(OUR_MATH) $(RACK_ARCH) -Wall -Wextra -Werror -Icore/include rack/test/jacks.cpp $(NATIVE) -o target/jacks
	target/jacks
	$(CXX) -std=c++11 $(RACK_MATH) $(OUR_MATH) $(RACK_ARCH) -Wall -Wextra -Werror -Icore/include rack/test/pattern.cpp $(NATIVE) -o target/pattern
	target/pattern
	$(STEP) done $@

cmp-reports: test-core test-cpp test-node
	$(STEP) start $@
	cmp $(REPORT)-rust.txt $(REPORT)-cpp.txt
	cmp $(REPORT)-rust.txt $(REPORT)-node.txt
	@echo "Pocket Instruments: three harnesses, $$(grep -c '^#' $(REPORT)-rust.txt) runs each, one report ($$(sha256sum < $(REPORT)-rust.txt | cut -c1-16))."
	$(STEP) done $@

cmp-weave: test-core test-cpp test-node
	$(STEP) start $@
	cmp $(WEAVE)-rust.txt $(WEAVE)-cpp.txt
	cmp $(WEAVE)-rust.txt $(WEAVE)-node.txt
	@echo "The weave (ENGINE.md section 16): $$(grep -c '^#' $(WEAVE)-rust.txt) views, the same cells natively (Rust's tests, C++) and from the .wasm ($$(sha256sum < $(WEAVE)-rust.txt | cut -c1-16))."
	$(STEP) done $@

cmp-beat: test-core test-cpp-beat test-node-beat
	$(STEP) start $@
	cmp $(BEAT)-rust.txt $(BEAT)-cpp.txt
	cmp $(BEAT)-rust.txt $(BEAT)-node.txt
	@echo "The beat file (docs/BEAT.md): $$(wc -l < $(BEAT)-rust.txt) cases, the same results from the Rust crate, libpi_beat.a and pi_beat.wasm, the core the referee ($$(sha256sum < $(BEAT)-rust.txt | cut -c1-16))."
	$(STEP) done $@

# Every voice: each scenario rendered by the C++ harness, one step a scenario, side by side;
# then each pair held to Node's bytes.
render-cpp-%: harness-cpp
	@target/harness --render harness/render-$*.json target/render-cpp-$*

test-renders: test-node $(addprefix render-cpp-,$(SCENARIOS))
	$(STEP) start $@
	node harness/compare.mjs --same $(foreach n,$(SCENARIOS),$(foreach s,table edges,$(foreach r,44100 48000 96000,target/render-cpp-$(n)-$(s)-$(r).f32 target/render-node-$(n)-$(s)-$(r).f32))) \
	  $(foreach n,$(LAYOUTS),$(foreach s,table edges,$(foreach r,44100 48000 96000,$(foreach c,16ch 17ch,target/render-cpp-$(n)-$(s)-$(r)-$(c).f32 target/render-node-$(n)-$(s)-$(r)-$(c).f32)))) \
	  $(foreach n,$(LOOPS),$(foreach s,table edges,$(foreach r,44100 48000 96000,$(foreach c,18ch 50ch,target/render-cpp-$(n)-$(s)-$(r)-$(c).f32 target/render-node-$(n)-$(s)-$(r)-$(c).f32))))
	$(STEP) done $@

test-wasm: build
	$(STEP) start $@
	@cmp -s $(WASM) web/pi_core.wasm || { echo "web/pi_core.wasm is not the .wasm just built: run 'make web' and commit it"; exit 1; }
	@cmp -s $(BEAT_WASM) web/pi_beat.wasm || { echo "web/pi_beat.wasm is not the .wasm just built: run 'make web' and commit it"; exit 1; }
	$(STEP) done $@

# P6, the ThreadSanitizer half: the core on one thread while another edits, loads and takes
# snapshots. harness/race.cpp says what is checked and harness/race.sh what must come out.
# Reads the Node report, so the Node harness runs first. Without clang++ it is skipped, and says so.
race: build test-node
	@if command -v clang++ >/dev/null; then \
	  sh harness/step.sh start $@ && \
	  echo "clang++ -std=c++17 -O1 -g -fsanitize=thread -Wall -Wextra -Werror -Icore/include harness/race.cpp $(NATIVE) -o target/race" && \
	  clang++ -std=c++17 -O1 -g -fsanitize=thread -Wall -Wextra -Werror -Icore/include harness/race.cpp $(NATIVE) -o target/race && \
	  sh harness/race.sh target/race fixtures $(REPORT)-node.txt && \
	  sh harness/step.sh done $@; \
	else echo "P6's ThreadSanitizer run skipped: no clang++."; sh harness/step.sh skip $@ "no clang++"; fi

# What a frame of pi_process costs, in nanoseconds, on the release library: idle, the minimum
# beat, all sixteen sounds (harness/bench.cpp says how). Not part of `make test`: a number, not
# a pass or fail. A change on the audio path records it before and after (AGENTS.md).
# Pinned to one CPU (BENCH_CPU): on a CPU of two dies, as this laptop's 7950X3D is, a run
# lands on either and reads ~2 ns apart (Session 29). `make pairs OLD=<another bench>` reads
# this build beside another, ten rounds interleaved, medians (harness/pairs.sh).
BENCH_CPU ?= 2
BENCH_PIN := $(if $(shell command -v taskset),taskset -c $(BENCH_CPU))
bench: build
	$(CXX) -std=c++17 -O2 -Wall -Wextra -Werror -Icore/include harness/bench.cpp $(NATIVE) -o target/bench
	$(BENCH_PIN) target/bench

OLD ?= target/old/bench
pairs: build
	$(CXX) -std=c++17 -O2 -Wall -Wextra -Werror -Icore/include harness/bench.cpp $(NATIVE) -o target/bench
	sh harness/pairs.sh $(BENCH_CPU) $(OLD) target/bench

# The differential fuzz (D102 item 4; harness/fuzz.cpp says what it covers and does not):
# `make fuzz OLD=<an older libpi_core.a>` builds it on that library and on this build's, runs
# seeds 1 to SEEDS on each, a chunk a CPU, and fails on any seed whose hash differs, naming it
# and how to find its first difference. The only check here that an efficiency change moves no
# byte on inputs no test was written for. Not in `make test`: it needs an older build. The
# harness must not call fmod, which the library carries as a weak symbol (fuzz.cpp's header).
# Session 40 (D105 item 11): a third library, this build with its debug assertions on (the cargo
# profile `guarded`, in its own target folder), runs the same seeds: every seed must finish and
# give fuzz-new's line. A guard that fires aborts its seed (the core's panic is an abort, and it
# has no way to print); the failure names the seed and the command whose backtrace names the guard.
SEEDS ?= 400
FUZZ_JOBS ?= $(shell nproc 2>/dev/null || echo 4)
GUARDED := target/guarded/guarded/libpi_core.a
# The core's panic handler reads nothing, so the guard's message is dropped and every panic in
# `pi_process` shares one call: a backtrace named the ABI's bounds check, not the guard. With
# tail merging off each keeps its own call, and gdb names the line (Session 40, planted).
GUARD_NAMES := -C llvm-args=-enable-tail-merge=false
fuzz: build
	@case "$(OLD)" in *.a) ;; *) echo "make fuzz OLD=<an older libpi_core.a> (OLD is $(OLD))"; exit 1;; esac
	@[ -f "$(OLD)" ] || { echo "make fuzz: no library at $(OLD)"; exit 1; }
	@! cmp -s "$(OLD)" $(NATIVE) || { echo "make fuzz: $(OLD) is this build's own library: nothing to compare (Session 36's review)"; exit 1; }
	$(CXX) -std=c++17 -O2 -Wall -Wextra -Werror -Icore/include harness/fuzz.cpp $(OLD) -o target/fuzz-old
	$(CXX) -std=c++17 -O2 -Wall -Wextra -Werror -Icore/include harness/fuzz.cpp $(NATIVE) -o target/fuzz-new
	cargo rustc -p pi-core --profile guarded --locked --target-dir target/guarded --crate-type staticlib -- $(ALIGN) $(GUARD_NAMES)
	$(CXX) -std=c++17 -O2 -Wall -Wextra -Werror -Icore/include harness/fuzz.cpp $(GUARDED) -o target/fuzz-guarded
	@for b in target/fuzz-old target/fuzz-new target/fuzz-guarded; do \
	  if nm "$$b" | grep -qE ' [TtWw] fmodf?$$'; then echo "make fuzz: $$b defines fmod (fuzz.cpp's header says why it must not)"; exit 1; fi; done
	@mkdir -p target/fuzz-runs
	@for b in old new; do \
	  seq 0 $$(( $(FUZZ_JOBS) - 1 )) | xargs -P $(FUZZ_JOBS) -I{} sh -c \
	    'n=$(SEEDS); j=$(FUZZ_JOBS); a=$$(( 1 + {} * n / j )); z=$$(( 1 + ({} + 1) * n / j )); if [ $$z -gt $$a ]; then target/fuzz-'$$b' $$a $$(( z - a )); fi > target/fuzz-runs/'$$b'-{}.txt' || exit 1; \
	  cat $$(seq -f "target/fuzz-runs/$$b-%g.txt" 0 $$(( $(FUZZ_JOBS) - 1 ))) | sort -n > target/fuzz-$$b.txt; done
	@[ $$(wc -l < target/fuzz-old.txt) -eq $(SEEDS) ] && [ $$(wc -l < target/fuzz-new.txt) -eq $(SEEDS) ] || { echo "make fuzz: a run did not give $(SEEDS) seeds"; exit 1; }
	@seq 0 $$(( $(FUZZ_JOBS) - 1 )) | xargs -P $(FUZZ_JOBS) -I{} sh -c \
	  'n=$(SEEDS); j=$(FUZZ_JOBS); a=$$(( 1 + {} * n / j )); z=$$(( 1 + ({} + 1) * n / j )); if [ $$z -gt $$a ]; then target/fuzz-guarded $$a $$(( z - a )); fi > target/fuzz-runs/guarded-{}.txt' 2>/dev/null || true
	@cat $$(seq -f "target/fuzz-runs/guarded-%g.txt" 0 $$(( $(FUZZ_JOBS) - 1 ))) | sort -n > target/fuzz-guarded.txt
	@if [ $$(wc -l < target/fuzz-guarded.txt) -ne $(SEEDS) ]; then \
	  cut -d' ' -f1 target/fuzz-guarded.txt > target/fuzz-runs/guarded-done.txt; \
	  s=$$(seq 1 $(SEEDS) | grep -vxF -f target/fuzz-runs/guarded-done.txt | head -1); \
	  echo "make fuzz: the guarded build (debug assertions on) did not finish seed $$s: a guard fired. To name it: gdb -batch -ex run -ex bt --args target/fuzz-guarded $$s 1"; \
	  exit 1; \
	fi
	@cmp -s target/fuzz-new.txt target/fuzz-guarded.txt || { echo "make fuzz: the guarded build finished every seed, but these lines are not this build's: $$(paste target/fuzz-new.txt target/fuzz-guarded.txt | awk '$$2 != $$4 { print $$1 }' | head -20 | tr '\n' ' ')"; exit 1; }
	@echo "make fuzz: the guarded build (debug assertions on) finished seeds 1 to $(SEEDS), every line this build's."
	@if cmp -s target/fuzz-old.txt target/fuzz-new.txt; then \
	  echo "make fuzz: seeds 1 to $(SEEDS), the same bytes as $(OLD) on every one."; \
	else \
	  d=$$(paste target/fuzz-old.txt target/fuzz-new.txt | awk '$$1 != $$3 || $$2 != $$4 {print $$1}'); \
	  echo "make fuzz: $$(echo "$$d" | wc -l) of $(SEEDS) seeds differ from $(OLD): $$(echo $$d | cut -c1-200)"; \
	  s=$$(echo "$$d" | head -1); \
	  echo "  the first difference: target/fuzz-old --dump $$s target/fuzz-a && target/fuzz-new --dump $$s target/fuzz-b && python3 -I harness/fuzz-firstdiff.py target/fuzz-a target/fuzz-b"; \
	  exit 1; \
	fi

# rust-toolchain.toml is the pin. mise.toml must name the same version, and so must the
# compiler that actually runs: mise sets RUSTUP_TOOLCHAIN, which wins over the file. For the
# same reason rustup does not fetch the file's targets by itself, so the wasm one is added
# here the first time, and so are rustfmt and Clippy, the gates' formatter and linter.
check-toolchain:
	@pin="$$(sed -n 's/^channel = "\(.*\)"/\1/p' rust-toolchain.toml)"; \
	mise_pin="$$(sed -n 's/^rust = "\(.*\)"/\1/p' mise.toml)"; \
	run="$$(rustc --version | cut -d' ' -f2)"; \
	[ -n "$$pin" ] || { echo "no channel in rust-toolchain.toml"; exit 1; }; \
	[ "$$pin" = "$$mise_pin" ] || { echo "rust-toolchain.toml pins $$pin but mise.toml says $$mise_pin"; exit 1; }; \
	[ "$$pin" = "$$run" ] || { echo "rust-toolchain.toml pins $$pin but rustc is $$run (run: mise install)"; exit 1; }; \
	rustup target list --installed | grep -qx wasm32-unknown-unknown || rustup target add wasm32-unknown-unknown; \
	rustup component list --installed | grep -q '^rustfmt' || rustup component add rustfmt; \
	rustup component list --installed | grep -q '^clippy' || rustup component add clippy

tools:
	@sh harness/tools.sh $(TOOLS)

# The formatters and Biome's linter at mise.toml's versions (issue 221): another version lays the
# code out differently. A prerequisite of the steps that use them (fmt, fmt-check, lint-js), so
# the gates refuse to run without them, and never of build or rack-lib: Rack's and the release's
# runners only compile, and have neither tool (pull request 225's first CI run).
check-formatters: tools
	@for t in biome clang-format; do want="$$(sed -n "s/^$$t = \"\(.*\)\"/\1/p" mise.toml)"; \
	  got="$$($$t --version 2>/dev/null | sed -n 's/^Version: //p; s/.*clang-format version \([0-9.]*\).*/\1/p')"; \
	  [ "$$want" = "$$got" ] || { echo "mise.toml pins $$t $$want but $$t is $${got:-missing} (run: mise install)"; exit 1; }; done

# P1's pass bar, checked on what was built rather than on what the source says.
# The static library is our one object plus Rust's precompiled compiler_builtins, which a
# linker takes only the members it needs from. So the test is what OUR object asks for:
# libc's memory routines and, if a panic path ever survives, abort. Nothing else.
check-p1: build
	$(STEP) start $@
	@size=$$(stat -c %s $(WASM)); \
	[ $$size -lt 64000 ] || { echo "P1: the .wasm is $$size bytes, over 64 KB (the bar was 50 KB until D104)"; exit 1; }; \
	if ar t $(NATIVE) | grep -qE '^(alloc|std)-'; then echo "P1: the static library holds alloc or std"; exit 1; fi; \
	wants="$$(nm -A --undefined-only $(NATIVE) 2>/dev/null | grep ':pi_core-' | awk '{print $$NF}' | sort -u | tr '\n' ' ')"; \
	for sym in $$wants; do case $$sym in memcpy|memset|memmove|memcmp|bcmp|abort) ;; \
	  *) echo "P1: the core's object needs $$sym"; exit 1;; esac; done; \
	if cargo tree -p pi-core --locked --edges normal --prefix none | tail -n +2 | grep -q .; then echo "P1: the core has a dependency"; exit 1; fi; \
	echo "P1: pi_core.wasm is $$size bytes. The core's object needs only: $$wants"
	$(STEP) done $@

# The beat crate held to the core's rules (D134 item 2), on what was built: no allocator, no
# standard library, no dependency, and its object asks for libc's memory routines and abort
# alone. (That its .wasm imports nothing is checked in Node: harness/beat.test.mjs.)
check-beat: build
	$(STEP) start $@
	@size=$$(stat -c %s $(BEAT_WASM)); \
	if ar t $(BEAT_NATIVE) | grep -qE '^(alloc|std)-'; then echo "beat: the static library holds alloc or std"; exit 1; fi; \
	wants="$$(nm -A --undefined-only $(BEAT_NATIVE) 2>/dev/null | grep ':pi_beat-' | awk '{print $$NF}' | sort -u | tr '\n' ' ')"; \
	for sym in $$wants; do case $$sym in memcpy|memset|memmove|memcmp|bcmp|abort) ;; \
	  *) echo "beat: the beat crate's object needs $$sym"; exit 1;; esac; done; \
	if cargo tree -p pi-beat --locked --edges normal --prefix none | tail -n +2 | grep -q .; then echo "beat: the beat crate has a dependency"; exit 1; fi; \
	echo "beat: pi_beat.wasm is $$size bytes, libpi_beat.a $$(stat -c %s $(BEAT_NATIVE)). Its object needs only: $$wants"
	$(STEP) done $@

# How releases are made (D150, D152; docs/RELEASING.md), checked on every run: rack/plugin.json
# and term/Cargo.toml carry one version; README.md's install words are .github/release-notes.md's;
# and every refusal of the release workflow, planted one at a time in a scratch copy, is refused
# for its reason by the same script the workflow runs (.github/release-test.sh). Needs sh and Node.
check-release:
	$(STEP) start $@
	@echo "One version for the plugin and the terminal: $$(sh .github/release.sh versions)"
	@sh .github/release.sh words && echo "The install words: README.md holds .github/release-notes.md's."
	@sh .github/release-test.sh
	$(STEP) done $@

# The record files, a decision or a pull request's changelog lines each (D197; issue 341): their
# form, and no decision number twice. Then the script's own tests.
check-records:
	$(STEP) start $@
	node harness/records.mjs check
	node --test harness/records.test.mjs
	$(STEP) done $@

# The reference patch as committed is what its script writes, byte for byte (issue 357). Not on the
# fast path: a change to the core, the bank's Amen Break or the script can each move it. Needs Node.
check-showcase:
	$(STEP) start $@
	node rack/patch/make-showcase.mjs --check
	$(STEP) done $@

# Every open question, and the next free decision number. Reads only.
open-questions:
	@node harness/records.mjs open

# At a release (docs/RELEASING.md, step 2): changes/ gathered into CHANGELOG.md's Unreleased.
changelog:
	@node harness/records.mjs gather

clean:
	cargo clean

# The browser page is served as plain files (GitHub Pages builds nothing), so the .wasm it
# loads is committed beside it. The build is reproducible, and `make test` fails if the
# committed copy is not the one just built.
web: build
	cp $(WASM) web/pi_core.wasm
	cp $(BEAT_WASM) web/pi_beat.wasm

# P4, the desktop half: web/ in headless Chromium and Firefox, its worklet's traces held
# against the Node report (web/desktop.mjs). Real time, about fifteen seconds a browser, so
# it is not part of `make test`. Needs `make test` first.
p4: tools
	sh harness/browsers.sh node web/desktop.mjs $(REPORT)-node.txt

# The listening page (web/listen.html) in the same two browsers: every key reaches its own
# voice, slider B reaches the engine, the sixteen samples load. About forty seconds a browser.
listen: tools
	sh harness/browsers.sh node web/listen.mjs

# The same server, left running, to listen by ear in a desktop browser (the voices, the samples,
# and the nine sound effects over the minimum beat): open the address it prints. Ctrl+C to stop.
hear:
	node web/listen.mjs --serve

# The phone page (web/rhythm.html) in the same two browsers: keys entered by pointer events,
# the worklet's trace and views held to the format 2 fixtures, every drawing held to its
# view, a reload, and P6's browser half (web/play.mjs says the bar). About two minutes a
# browser, side by side. Needs `make test` first, for the Node report. Then web/hit.mjs (issue 150): the page
# at 390 by 844 in Chromium, every key, function key and slider pressed by position (D139).
# Then web/install.mjs (issue 7, D158): installable by Chromium's own checks, network first,
# and after one visit, with the network off, the page loads and plays.
# D185: each of the four fails on any refusal of the page's Content Security Policy that its
# browser reports, read from the browser (web/browsers.mjs), the page shipping nothing for it.
# Issue 211: the four run side by side, each its own server on its own port and its own throwaway
# profile (as each script always made them), no check changed; muted since D205 (web/browsers.mjs). A browser that
# is not installed is skipped and says so; none at all is exit 2, as web/play.mjs's own rule.
# harness/browsers.sh runs them so that no browser outlives an interrupted run (Ctrl+C, a timeout, a
# script killed outright), and each script closes its own on any exit (web/browsers.mjs).
PLAY_STEPS := play-chromium play-firefox play-hit play-install play-measure
play:
	$(STEP) reset
	@$(MAKE) --no-print-directory play-all
	$(STEP) table

play-all: tools
	@command -v chromium >/dev/null || command -v firefox >/dev/null || { echo "play: no browser to run in"; exit 2; }
	@sh harness/browsers.sh $(MAKE) --no-print-directory -j4 --output-sync=target $(PLAY_STEPS)

play-chromium play-firefox: play-%:
	@if command -v $* >/dev/null; then \
	  sh harness/step.sh start $@ && echo "node web/play.mjs $(REPORT)-node.txt $*" && node web/play.mjs $(REPORT)-node.txt $* && sh harness/step.sh done $@; \
	else echo "play $*: not installed, skipped"; sh harness/step.sh skip $@ "no $* on the PATH"; fi

play-hit:
	$(STEP) start $@
	node web/hit.mjs
	$(STEP) done $@

play-install:
	$(STEP) start $@
	node web/install.mjs
	$(STEP) done $@

# The measuring page of issue 306 (web/measure.html): it loads, and its numbers are the instrument's.
# About three seconds, started when the first of the four above ends, so the wall time does not move.
play-measure:
	$(STEP) start $@
	node web/measure.mjs
	$(STEP) done $@

# The terminal host (docs/TERMINAL.md, D123): its own crate and workspace in term/, linked to the
# static library just built and checked. `make term` writes term/target/release/pocket-instruments (D125).
# Needs ALSA's headers (libasound2-dev, alsa-lib) for cpal. TERM_FEATURES=pipewire adds cpal's
# PipeWire host (needs libpipewire and clang).
TERM_CARGO = PI_CORE_LIB=$(CURDIR)/$(NATIVE) PI_BEAT_LIB=$(CURDIR)/$(BEAT_NATIVE) cargo
term: build
	$(TERM_CARGO) build --release --locked --manifest-path term/Cargo.toml $(if $(TERM_FEATURES),--features $(TERM_FEATURES))

# P2 through the terminal host: every fixture, its keys as the bytes a terminal sends, through
# the host's reader, map and latches (term/tests/fixtures.rs); its report must be the other
# three's bytes. Then every key of the shared map in hold and tap, and every light on both
# screens in colour and with none (term/tests/keys.rs, screens.rs).
# Split for issue 211: the terminal's tests (test-term) run beside the core's, and term-test
# compares once both reports are written. `make term-test` alone runs the core's tests too.
test-term: build
	$(STEP) start $@
	PI_REPORT=$(REPORT)-term.txt $(TERM_CARGO) test --release --locked --manifest-path term/Cargo.toml -q
	$(STEP) done $@

term-test: test-term test-core
	cmp $(REPORT)-rust.txt $(REPORT)-term.txt
	@echo "The terminal host: the fixtures through its own key path, $$(grep -c '^#' $(REPORT)-term.txt) runs, the same report ($$(sha256sum < $(REPORT)-term.txt | cut -c1-16)); every key in hold and tap; every light on both screens."

# The terminal's kept pictures (D165 item 4, issue 229): design/term/*.ans and the README's
# design/term-*.svg, each a scene played from fixed inputs and painted from the grid by
# term/tests/pictures.rs. test-term fails on a stale one and names it; this writes them all.
# Run it after a change the terminal shows, and commit design/.
term-pictures: build
	PI_WRITE_PICTURES=1 $(TERM_CARGO) test --release --locked --manifest-path term/Cargo.toml -q --test pictures -- --nocapture
