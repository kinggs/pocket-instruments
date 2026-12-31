# The Rack plugin. `make install` builds the Rust core, then the C++, then puts the plugin in
# Rack's user folder: P3's one step. The Rack SDK lives outside the repo (docs/history/PLAN.md, Machine state).
RACK_DIR ?= $(HOME)/.local/opt/Rack-SDK-2.6.6

# The maths flags, shared with rack/test/jacks.cpp (math.mk says why). compile.mk appends
# EXTRA_FLAGS after its own, so ours win.
include math.mk
EXTRA_FLAGS += $(OUR_MATH)
# Warnings are errors (issue 221), on top of the SDK's -Wall -Wextra, but one: GCC's
# -Warray-bounds in the SDK's Port.hpp, setChannels's loop, inlined into Rhythm.cpp's
# setChannels(PI_TRACKS). GCC cannot see that a port has at most 16 channels; the warning is
# the SDK's, raised after inlining, so -isystem does not quiet it. It is still printed.
EXTRA_FLAGS += -Werror -Wno-error=array-bounds

# Which Rust target goes with the Rack target the SDK is about to pick (its arch.mk).
include $(RACK_DIR)/arch.mk
RUST_TARGET_lin-x64   := x86_64-unknown-linux-gnu
RUST_TARGET_win-x64   := x86_64-pc-windows-gnu
RUST_TARGET_mac-x64   := x86_64-apple-darwin
RUST_TARGET_mac-arm64 := aarch64-apple-darwin
RUST_TARGET := $(RUST_TARGET_$(ARCH_NAME))
ifeq ($(RUST_TARGET),)
$(error No Rust target for Rack's $(ARCH_NAME))
endif
PI_LIB := ../target/$(RUST_TARGET)/release/libpi_core.a
# The beat file's reader and writer (beat/, D134; issue 140), for the menu's Open and Save beat
# file (issue 142). The root's rack-lib builds it beside the core, with the same flags.
PI_BEAT_LIB := ../target/$(RUST_TARGET)/release/libpi_beat.a

FLAGS += -I../core/include -I../beat/include -Ibuild
# A scratch build for Rack's screenshot mode fills the face by hand (Rhythm.cpp, PI_FACE_SHOT):
# `make PI_FACE_SHOT=1 install RACK_USER_DIR=<scratch>`. Never shipped.
ifdef PI_FACE_SHOT
FLAGS += -DPI_FACE_SHOT=$(PI_FACE_SHOT)
endif
# A scratch build for the hit test in screenshot mode (hittest.sh; issue 150): every key, function
# key and slider pressed through Rack's own dispatch, held to make_panel.py --positions. Never shipped.
ifdef PI_HIT_TEST
FLAGS += -DPI_HIT_TEST=1
build/src/Rhythm.cpp.o: build/hit-points.inc
endif
SOURCES += $(wildcard src/*.cpp)
# After our objects, so the linker takes from the archive only what they ask for.
OBJECTS += $(PI_LIB) $(PI_BEAT_LIB)

# D50: the starter pack ships inside the plugin, as the engine reads it (samples/raw/),
# copied in at build time so the repo holds one copy.
PACK := $(patsubst ../samples/raw/%,res/samples/%,$(wildcard ../samples/raw/*.s16)) res/samples/tracks.txt
# The Rhythm module's panel (design/make_panel.py draws it) and its typeface with the licence.
PACK += res/panel.svg res/panel-pattern.svg res/panel-breakout.svg res/fonts/JetBrainsMono-ExtraBold.ttf res/fonts/OFL.txt
# D77 item 5: the MIT notice of the stmlib and Plaits code the effects port, beside the OFL.
PACK += res/stmlib-plaits-MIT.txt
# The bank (docs/BANK.md; D141 item 5, proposed; issue 164): beats/ copied in as the files are,
# as the starter pack is, and read with pib_read when a beat is wanted (Rhythm.cpp, "The bank").
PACK += $(patsubst ../beats/%,res/beats/%,$(wildcard ../beats/*.beat)) res/beats/bank.txt
# D208: the Rust standard library's notices, the toolchain's own file, and our own licence.
PACK += res/rust-std-COPYRIGHT.html LICENSE
DISTRIBUTABLES += res LICENSE

include $(RACK_DIR)/plugin.mk

# D223: the modules not published yet are hidden in plugin.json, so `make dist` and everything CI
# builds hide them. `make install` is for trying things, so it shows them: the flag is set to false
# in the package it installs, not in the repository. `make install AS_RELEASED=1` installs what a
# release holds. The package it leaves in dist/ is not one to hand out: check-dist.sh refuses it.
UNPUBLISHED := $(basename $(notdir $(wildcard unpublished/*.md)))
ifeq ($(AS_RELEASED),)
ifneq ($(UNPUBLISHED),)
install: show-unpublished
.PHONY: show-unpublished
show-unpublished: dist
	jq --arg show '$(UNPUBLISHED)' '($$show | split(" ")) as $$s | (.modules[] | select(.slug | IN($$s[])) | .hidden) = false' plugin.json > dist/$(SLUG)/plugin.json
	cd dist && tar --no-xattrs -c $(SLUG) | zstd -f -$(ZSTD_COMPRESSION_LEVEL) -o "$(SLUG)"-"$(VERSION)"-$(ARCH_NAME).vcvplugin
	@echo "D223: shown for testing, hidden in a release: $(UNPUBLISHED)"
endif
endif

all: $(PACK)
dist: $(PACK)
res/samples/%: ../samples/raw/%
	@mkdir -p res/samples
	cp $< $@
res/samples/tracks.txt: ../samples/tracks.txt
	@mkdir -p res/samples
	cp $< $@
res/panel.svg res/panel-pattern.svg res/panel-breakout.svg: res/%: ../design/%
	@mkdir -p res
	cp $< $@
res/fonts/%: ../design/fonts/%
	@mkdir -p res/fonts
	cp $< $@
res/stmlib-plaits-MIT.txt: ../core/stmlib-plaits-MIT.txt
	@mkdir -p res
	cp $< $@
LICENSE: ../LICENSE
	cp $< $@
# tr: on Windows rustc answers with backslashes.
res/rust-std-COPYRIGHT.html: ../rust-toolchain.toml
	@mkdir -p res
	cp "$$(rustc --print sysroot | tr '\\' /)/share/doc/rust/COPYRIGHT-library.html" $@
res/beats/%: ../beats/%
	@mkdir -p res/beats
	cp $< $@

# cargo decides for itself whether anything changed, so always ask it.
.PHONY: FORCE
$(PI_LIB): FORCE
	$(MAKE) --no-print-directory -C .. rack-lib T=$(RUST_TARGET)
$(PI_BEAT_LIB): $(PI_LIB)

# The fixtures and their traces, as C++ initialisers. Never retyped by hand.
# One jq a file: given them all at once, jq's exit status is the last file's alone, so a
# fixture it refused in the middle of the list was dropped and the build went on (found in
# Session 10, when CI built happily past three "not fixture format 1" errors).
build/fixtures.inc: fixtures.jq $(wildcard ../fixtures/*.json)
	@mkdir -p build
	@rm -f $@
	for f in ../fixtures/*.json; do jq -r -f fixtures.jq "$$f" || exit 1; done > $@.tmp
	mv $@.tmp $@
build/src/Probe.cpp.o: build/fixtures.inc

# The same for the Rhythm module's self-test: the format 2 fixtures, with their views.
build/rhythm-fixtures.inc: rhythm.jq $(wildcard ../fixtures/*.json)
	@mkdir -p build
	@rm -f $@
	for f in ../fixtures/*.json; do jq -r -f rhythm.jq "$$f" || exit 1; done > $@.tmp
	mv $@.tmp $@
build/src/Rhythm.cpp.o: build/rhythm-fixtures.inc

# The beat files the fixtures name (../fixtures/*.beat), as C++ raw strings, for the self-test
# to open through the module's own beat path (issue 142). Never retyped.
build/rhythm-beats.inc: $(wildcard ../fixtures/*.beat)
	@mkdir -p build
	for f in ../fixtures/*.beat; do [ -e "$$f" ] || continue; printf '{"%s", R"PIBEAT(' "$$(basename "$$f")"; cat "$$f"; printf ')PIBEAT"},\n'; done > $@.tmp
	mv $@.tmp $@
build/src/Rhythm.cpp.o: build/rhythm-beats.inc

# The hit test's boxes (PI_HIT_TEST): the keys', function keys' and sliders' rows of the
# positions table, as C++ initialisers. Never retyped.
build/hit-points.inc: ../design/make_panel.py FORCE
	@mkdir -p build
	uv run -q ../design/make_panel.py --positions | awk -F' *[|] *' '$$2 ~ /^(key [0-9]+|slider [AB] [(]travel[)]|sound|pattern|bpm|function|fx|play|write)$$/ { printf "{\"%s\", %sf, %sf, %sf, %sf},\n", $$2, $$3, $$4, $$5, $$6 }' > $@.tmp
	[ "$$(wc -l < $@.tmp)" = 25 ] || { echo "hit-points.inc: not 25 widgets"; exit 1; }
	mv $@.tmp $@

# The build stamp: the commit, and when the repository holds changes not committed,
# "-dirty" and the minute it was built. Rack's log says it at load and each module's menu
# shows it, so a restarted Rack can be checked against `git log`. stamp.inc is replaced only
# when the stamp changes, so a clean tree does not rebuild; outside git it says "unknown".
# PI_COMMIT names the commit where git cannot be asked, as it does for the terminal
# (term/build.rs): CI's Linux build runs in an Ubuntu 16.04 container, where alpha.2's package
# was stamped "unknown" (issue 288). Its first seven characters are used. ci-load.sh holds
# every package's stamp to the commit CI built.
ifneq ($(PI_COMMIT),)
STAMP_COMMIT := $(shell printf '%.7s' '$(PI_COMMIT)')
else
STAMP_COMMIT := $(shell git rev-parse --short=7 HEAD 2>/dev/null || echo unknown)
endif
STAMP := $(STAMP_COMMIT)$(shell test -n "$$(git status --porcelain -- .. 2>/dev/null)" && date '+-dirty %Y-%m-%d %H:%M')
build/stamp.inc: FORCE
	@mkdir -p build
	@echo '#define PI_BUILD "$(STAMP)"' > build/stamp.new
	@cmp -s build/stamp.new $@ || cp build/stamp.new $@
build/src/plugin.cpp.o: build/stamp.inc

# P3 ⚠ (PROOFS.md P1): the plugin must not need Rust's unwinder, and the core must be inside it.
# On every target CI links (P5). Linux asks the dynamic table. A DLL has none to ask, but the
# linked file keeps its COFF symbols until `dist` strips its copy. On macOS the plugin links
# with -undefined dynamic_lookup, so a missing symbol links anyway and only this check sees
# it; Mach-O names carry a leading underscore.
ifdef ARCH_LIN
PI_NM := nm -D
else
PI_NM := nm
endif
all: check-link
.PHONY: check-link
check-link: $(TARGET)
	@if $(PI_NM) --undefined-only $(TARGET) | grep -E 'rust_eh_personality|_Unwind_Resume.*rust|__rust' ; then echo "P3: the plugin needs a Rust runtime symbol"; exit 1; fi
	@$(PI_NM) --defined-only $(TARGET) | grep -qE ' T _?pi_process$$' || { echo "P3: pi_process is not in the plugin"; exit 1; }
	@$(PI_NM) --defined-only $(TARGET) | grep -qE ' T _?pib_read$$' || { echo "P3: pib_read (the beat file) is not in the plugin"; exit 1; }
	@echo "P3: $(TARGET) holds the core and needs no Rust runtime symbol."

# Rack itself, headless, on four probes and the Rhythm modules at three sample rates, two patches of 20 seconds
# each: patterns-change-playing takes 12.5 s a pass (issue 142). See selftest.sh.
.PHONY: selftest
selftest:
	./selftest.sh 20 44100
	./selftest.sh 20 48000
	./selftest.sh 20 96000

# The patch Kenny opens for P3: a Fundamental LFO's square as the clock into one probe
# (swing-length-change, track 2) and a second probe on its own clock (straight-sixteenths,
# track 0), both into a Scope; and a quiet sine to the audio module, so a dropout is heard.
.PHONY: patch
patch: build/P3.vcv
build/P3.vcv: patch/patch.json
	@mkdir -p build
	tar -C patch -c patch.json | zstd -q -f -o $@

# The patch for hearing the drums: one probe on its own clock playing straight-sixteenths
# (bass drum on the beat, snare on two and four, closed hats on every sixteenth), its AUDIO
# into both sides of the audio module. Choose the PulseAudio driver there (docs/history/PLAN.md).
.PHONY: sound
sound: build/Sound.vcv
build/Sound.vcv: patch/sound.json
	@mkdir -p build
	tar -C patch --transform 's/^sound.json$$/patch.json/' -c sound.json | zstd -q -f -o $@

# The reference patch (patch/make-showcase.mjs writes showcase.json): one Rhythm module with
# every kind of jack in use, and only Rack's own modules (Core and Fundamental). For trying it,
# testing by hand, the showcase and screenshots. Open it in Rack and press play.
.PHONY: showcase
showcase: build/Showcase.vcv
# Before it packs, it holds showcase.json to ported.json, the record of the last patch Kenny tuned
# in Rack and saved (patch/README.md): module for module, param for param, cable for cable.
build/Showcase.vcv: patch/showcase.json patch/ported.json patch/diff-showcase.mjs patch/modules.mjs
	node patch/diff-showcase.mjs --check patch/ported.json patch/showcase.json
	@mkdir -p build
	tar -C patch --transform 's/^showcase.json$$/patch.json/' -c showcase.json | zstd -q -f -o $@
