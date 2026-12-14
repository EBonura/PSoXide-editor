# PSoXide development commands.
#
# Cargo workspaces:
#   root   - no_std shared crates (psx-hw, psx-iso, psx-trace)
#   editor - host-side editor/content pipeline crates
#   emu    - host-side emulator/frontend crates
#   engine - PSX runtime engine crates
#   sdk    - MIPS target SDK crates
#
# Standalone tool crates live under tools/* and are gated explicitly.
#
# SDK and engine examples are compiled individually with explicit PSX
# cargo flags from this Makefile.

.PHONY: help check test test-all quick canaries fmt fmt-check lint lint-policy-guard runtime-numeric-guard clean clean-guest-stage run run-fast run-live run-release editor-ui-screenshot ui-screens ui-bless preview-golden pgo web web-bundle web-stage-disc itch-web validate validate-repeat validate-bless \
        test-sdk \
        psxed assets \
	examples hello-tri hello-tri-disc hello-input hello-input-disc hello-ot hello-ot-disc \
	hello-tex hello-tex-disc hello-gte hello-gte-disc hello-audio hello-audio-disc \
	hello-cdda hello-cdda-disc \
	hello-pack hello-pack-fixture hello-pack-disc verify-hello-pack \
	cdda-read-contention cdda-read-contention-disc \
	run-tri run-input run-ot run-tex run-gte run-audio run-cdda probe-cdda-audio \
	showcase-text showcase-text-disc run-showcase-text \
	game-pong game-pong-disc run-game-pong \
	game-magikaaaaaarp-pong game-magikaaaaaarp-pong-disc magikaaaaaarp-pong-spectrum run-game-magikaaaaaarp-pong probe-magikaaaaaarp-pong-audio \
	cortex-ignition-v1-project-disc cortex-ignition-v1-project-disc-boot-trace cortex-ignition-v1-hardware-diagnostic-disc cortex-ignition-v1-preburn-local cortex-ignition-v1-preburn-struct cortex-ignition-v1-preburn-disc-reads cortex-ignition-v1-preburn-internal cortex-ignition-v1-preburn-cdda-audio cortex-ignition-v1-bringup-report cortex-ignition-v1-burn-candidate \
	game-breakout game-breakout-disc run-game-breakout \
        game-invaders game-invaders-disc run-game-invaders \
        showcase-3d showcase-3d-disc run-showcase-3d \
        showcase-model showcase-model-disc run-showcase-model \
        showcase-lights showcase-lights-disc run-showcase-lights \
	showcase-fog showcase-fog-disc run-showcase-fog \
	showcase-particles showcase-particles-disc run-showcase-particles \
	hardware-tests hardware-tests-disc hwtest-radius-disc run-hardware-tests \
	hwtest-run hwtest-diff hwtest-baseline hwtest-compare hwtest-verify-code \
	hello-engine hello-engine-disc run-hello-engine \
	cook-playtest build-editor-playtest link-order profile-demo3 profile-demo3-forward \
	profile-demo3-paced20 profile-demo3-paced20-forward profile-demo3-disc-stream \
	profile-demo3-disc-stream-forward profile-demo7-camera-sweep

help:
	@echo "PSoXide targets:"
	@echo ""
	@echo "  Emulator / host:"
	@echo "    make check        - cargo check on all workspaces and tools"
	@echo "    make test         - the editor's own tests (UI, MCP server, preview, psxed-project)"
	@echo "    make test-all     - every crate of the workspace, the SDK's and the emulator's included"
	@echo "    make canaries     - commercial-game canary tests (Milestones D-K)"
	@echo "    make fmt          - format all code"
	@echo "    make lint         - clippy -D warnings"
	@echo "    make lint-policy-guard"
	@echo "                      - assert Cargo workspace lint policy stays in sync"
	@echo "    make runtime-numeric-guard"
	@echo "                      - reject floats/wide ints in PS1 runtime code"
	@echo "    make clean        - cargo clean all workspaces"
	@echo "    make run          - launch the desktop frontend with an optimised editor"
	@echo "    make run-fast     - launch with faster editor rebuilds and a slower viewport"
	@echo "    make quick        - quick gate for a UI change: clippy and the UI suite (full gates before landing)"
	@echo "    make run-live     - launch the editor with the live MCP server (EDITOR_PROJECT=projects/<name>)"
	@echo "    make preview-golden - print the preview hashes of the reference levels after an intended change"
	@echo "    make run-release  - launch the fully optimised desktop frontend"
	@echo "    make editor-ui-screenshot"
	@echo "                      - render the exact editor view to PNG without opening a window"
	@echo "    make pgo          - PGO-optimised frontend build (PGO_GAME=<.cue/.exe>; ~2x faster core)"
	@echo "    make web          - serve the wasm web build locally (release, :8080)"
	@echo "    make web-bundle   - build wasm and stage the streamed demo-disc files"
	@echo "    make itch-web     - build, validate, and push the complete itch player"
	@echo "    make validate     - run exact-hash validation matrix"
	@echo "    make validate-repeat"
	@echo "                      - run exact-hash validation 3 times for determinism"
	@echo "    make validate-bless"
	@echo "                      - update exact-hash validation baselines"
	@echo "    make test-sdk     - build every SDK example + run Milestone-C regression suite"
	@echo "    make profile-demo3 - cook/build demo3 BIN and dump streamed screenshot/profile"
	@echo "    make profile-demo3-forward - streamed demo3 profile while holding forward"
	@echo "    make profile-demo3-paced20 - alias for streamed 20Hz visual cadence telemetry"
	@echo "    make profile-demo3-paced20-forward - streamed paced20 profile while holding forward"
	@echo "    make profile-demo3-disc-stream - build/play demo3 from BIN and measure CD streaming"
	@echo "    make profile-demo3-disc-stream-forward - same, while holding forward"
	@echo "    make profile-demo7-camera-sweep - streamed demo7 deterministic camera sweep profile"
	@echo ""
	@echo "  SDK examples (build burnable .cue + .bin discs):"
	@echo "    make examples     - build every public example disc"
	@echo "    make psxed        - build the content-pipeline CLI"
	@echo "    make assets       - cook source assets via psxed"
	@echo "    make hello-tri-disc    - build the direct-GP0 triangle demo disc"
	@echo "    make hello-input-disc  - build the pad-poll demo disc"
	@echo "    make hello-ot-disc     - build the DMA linked-list demo disc"
	@echo "    make hello-tex-disc    - build the CLUT texture demo disc"
	@echo "    make hello-gte-disc    - build the GTE perspective-transform demo disc"
	@echo "    make hello-audio-disc  - build the imported SPU sample demo disc"
	@echo "    make hello-cdda-disc   - build the CD-DA playback demo disc"
	@echo "    make hello-pack-disc   - build the WORLD.PAK CD-streaming smoke-test disc"
	@echo "    make verify-hello-pack - run hello-pack headless + assert ALL PASS"
	@echo "    make showcase-text"
	@echo "                      - build the text / font capabilities showcase disc"
	@echo "    make game-pong-disc - build the Pong mini-game disc"
	@echo "    make game-magikaaaaaarp-pong"
	@echo "                      - build the magikAAAAArp Pong mini-game"
	@echo "    make game-magikaaaaaarp-pong-disc"
	@echo "                      - build magikAAAAArp Pong as a CD-DA disc"
	@echo "    make magikaaaaaarp-pong-spectrum"
	@echo "                      - bake the GONCHAROV spectrum visualizer asset"
	@echo "    make game-breakout-disc - build the Breakout mini-game disc"
	@echo "    make game-invaders-disc - build the Space Invaders mini-game disc"
	@echo "    make showcase-3d-disc    - build the 3D geometry showcase disc"
	@echo "    make showcase-model-disc - build the animated native-model demo disc"
	@echo "    make showcase-lights-disc - build the 4-point-light demo disc"
	@echo "    make showcase-fog-disc   - build the fog / full-GTE-pipeline demo disc"
	@echo "    make showcase-particles-disc - build the particle-pool demo disc"
	@echo "    make hardware-tests-disc - build the visual PS1 hardware test suite"
	@echo "    make run-tri      - build + boot hello-tri as a disc"
	@echo "    make run-input    - build + boot hello-input as a disc"
	@echo "    make run-ot       - build + boot hello-ot as a disc"
	@echo "    make run-tex      - build + boot hello-tex as a disc"
	@echo "    make run-gte      - build + boot hello-gte as a disc"
	@echo "    make run-audio    - build + boot hello-audio as a disc"
	@echo "    make run-cdda     - build + boot hello-cdda with a mixed-mode disc"
	@echo "    make probe-cdda-audio - render hello-cdda audio to a WAV + silence check"
	@echo "    make probe-magikaaaaaarp-pong-audio"
	@echo "                      - render magikAAAAArp Pong CD-DA to a WAV + silence check"
	@echo "    make cortex-ignition-v1-hardware-diagnostic-disc"
	@echo "                      - build cortex_ignition_v1 with TV-visible boot color checkpoints"
	@echo "    make cortex-ignition-v1-preburn-local"
	@echo "                      - run local structural/headless/audio/CD probes before burning"
	@echo "    make cortex-ignition-v1-preburn-streaming-guard"
	@echo "                      - fail if CD-DA plus room-streaming telemetry is absent or red"
	@echo "    make cortex-ignition-v1-bringup-report"
	@echo "                      - summarize latest cortex_ignition_v1 bringup logs"
	@echo "    make cortex-ignition-v1-burn-candidate"
	@echo "                      - run the preburn checks and fail on WARN/MISSING report rows"
	@echo "    make run-showcase-text"
	@echo "                      - build + boot the text capabilities showcase disc"
	@echo "    make run-game-pong     - build + boot the Pong mini-game disc"
	@echo "    make run-game-magikaaaaaarp-pong"
	@echo "                      - build + boot magikAAAAArp Pong with CD-DA"
	@echo "    make run-game-breakout - build + boot the Breakout mini-game disc"
	@echo "    make run-game-invaders - build + boot the Space Invaders mini-game disc"
	@echo "    make run-showcase-3d - build + boot the 3D geometry showcase disc"
	@echo "    make run-showcase-model - build + boot the animated model demo disc"
	@echo "    make run-showcase-lights - build + boot the 4-point-light demo disc"
	@echo "    make run-showcase-fog - build + boot the fog demo disc"
	@echo "    make run-showcase-particles - build + boot the particle demo disc"
	@echo "    make run-hardware-tests - build + boot the visual hardware test suite"

run:
	cd emu && cargo run -p psoxide-emulator --features editor

run-fast:
	cd emu && cargo run -p psoxide-emulator --features editor --profile run-fast

# The editor with the live MCP server (127.0.0.1:7355/mcp, loopback only): an
# agent takes window screenshots and clicks, drags and types in the open
# editor beside you. Opt-in, because the port has no authentication.
run-live:
	cd emu && cargo run -p psoxide-emulator --features editor,mcp -- --editor --windowed $(if $(strip $(EDITOR_PROJECT)),--editor-project "$(abspath $(EDITOR_PROJECT))",)

EDITOR_UI_PROJECT ?= projects/default
EDITOR_UI_VIEW ?= animation
EDITOR_UI_RESOURCE ?= Stand To Roll
EDITOR_UI_OUT ?= /tmp/psoxide-editor-ui.png
EDITOR_UI_FRAME_SELECTED ?= 0

editor-ui-screenshot:
	cargo run -p psoxide-emulator --features editor -- dump-editor-ui \
		--project "$(EDITOR_UI_PROJECT)" \
		--view "$(EDITOR_UI_VIEW)" \
		$(if $(strip $(EDITOR_UI_RESOURCE)),--resource "$(EDITOR_UI_RESOURCE)",) \
		$(if $(filter 1 true yes,$(EDITOR_UI_FRAME_SELECTED)),--frame-selected,) \
		--out "$(EDITOR_UI_OUT)"

# Golden screenshots of the grid editor (1920 x 1080, rasterised on the CPU).
# They run with `cargo test --workspace` like any test; `ui-bless` rewrites
# editor/crates/psxed-ui/golden/*.png after an intended layout change.
ui-screens:
	cargo test -p psxed-ui --lib grid_screens

ui-bless:
	PSXED_BLESS=1 cargo test -p psxed-ui --lib grid_screens

# The 3D preview of every reference level, hashed (the GOLDEN table of
# emu/crates/frontend/src/editor_preview/perf.rs). `make test` fails when a
# level, the SDK or the preview changes what is drawn; after an intended
# change this prints the table to paste over the old one.
preview-golden:
	PREVIEW_GOLDEN=print cargo test -p psoxide-emulator --features editor reference_levels_draw -- --nocapture 2>/dev/null | grep '^    ("'

run-release:
	cd emu && cargo run -p psoxide-emulator --features editor --release

# CI and the web deploy deliberately skip PGO: rustc's PGO does not
# target wasm (browsers JIT-optimize at runtime instead), and no CI
# pipeline ships native binaries -- fast local builds come from this
# target.
#
# Profile-guided release build. Interpreters are the canonical PGO
# winner: measured 8.1s -> 3.9s (-52%) on the 500M-instruction ALTTP
# benchmark, identical VRAM/display hashes. Trains on PGO_GAME (any
# .cue/.exe; pick something representative of what you'll run) plus a
# short homebrew run, then rebuilds with the merged profile. The .profdata
# is toolchain-specific scratch, never committed. Plain `make run` /
# cargo builds are unaffected (no default RUSTFLAGS).
PGO_DIR := target/pgo-profiles
pgo:
ifndef PGO_GAME
	$(error PGO_GAME is required, e.g. make pgo PGO_GAME=path/to/game.cue)
endif
	rm -rf $(PGO_DIR)
	cd emu && RUSTFLAGS="-Cprofile-generate=$(abspath $(PGO_DIR))" \
		cargo build -p psoxide-emulator --release --features editor,mcp
	target/release/psoxide-emulator launch --path "$(PGO_GAME)" --steps 500000000
	target/release/psoxide-emulator launch --path "$(PGO_GAME)" --steps 150000000
	"$$(rustc --print sysroot)"/lib/rustlib/*/bin/llvm-profdata merge \
		-o $(PGO_DIR)/merged.profdata $(PGO_DIR)/*.profraw
	cd emu && RUSTFLAGS="-Cprofile-use=$(abspath $(PGO_DIR))/merged.profdata" \
		cargo build -p psoxide-emulator --release --features editor,mcp
	@echo "PGO build ready: target/release/psoxide-emulator"

# Serve the emulator-only wasm build locally (optimized) at http://127.0.0.1:8080.
# `env -u NO_COLOR` works around trunk choking on the NO_COLOR=1 shell env.
web:
	@-lsof -ti tcp:8080 | xargs kill -9 2>/dev/null || true
	cd emu/crates/frontend && env -u NO_COLOR trunk serve --release

# A Trunk build replaces dist, so the streamed disc must be staged afterward.
# Keeping this in one target prevents a valid wasm shell from being published
# without the manifest and disc pieces it fetches at runtime.
TRUNK ?= trunk
GH ?= gh
BUTLER ?= butler
WEB_FRONTEND_DIR := emu/crates/frontend
WEB_DIST_DIR := $(WEB_FRONTEND_DIR)/dist
WEB_DISC_RELEASE_REPO ?= EBonura/PSoXide
ITCH_WEB_CHANNEL ?= bonnie-studios/psoxide:html5
ITCH_WEB_VERSION ?= $(shell tr -d '[:space:]' < VERSION)
WEB_RUSTFLAGS := -C target-feature=+simd128 -C link-arg=-zstack-size=16777216

web-bundle:
	@command -v $(TRUNK) >/dev/null || { echo "web-bundle: trunk is required"; exit 1; }
	cd $(WEB_FRONTEND_DIR) && env -u NO_COLOR RUSTFLAGS='$(WEB_RUSTFLAGS)' \
		$(TRUNK) build --release --public-url ./
	$(MAKE) web-stage-disc

web-stage-disc:
	@command -v $(GH) >/dev/null || { echo "web-stage-disc: gh is required"; exit 1; }
	$(GH) release download web-disc --repo $(WEB_DISC_RELEASE_REPO) --clobber \
		--pattern 'demo-disc.cue' --pattern 'web-manifest.txt' \
		--pattern 'demo-data.bin.gz' --pattern 'track-*.flac' \
		--dir $(WEB_DIST_DIR)
	$(PSOXIDE_DEV) verify-web-dist --public-disc $(WEB_DIST_DIR)

itch-web: web-bundle
	@command -v $(BUTLER) >/dev/null || { echo "itch-web: butler is required"; exit 1; }
	$(BUTLER) push $(WEB_DIST_DIR) $(ITCH_WEB_CHANNEL) --userversion "$(ITCH_WEB_VERSION)"

validate:
	cd emu && cargo run -p psoxide-emulator --features editor --release -- validate --manifest ../validation/suite.ron

validate-repeat:
	cd emu && cargo run -p psoxide-emulator --features editor --release -- validate --manifest ../validation/suite.ron --repeat 3

validate-bless:
	cd emu && cargo run -p psoxide-emulator --features editor --release -- validate --manifest ../validation/suite.ron --bless

# engine/, sdk/ and the content crates are hydrated from the SDK, which runs their own checks, tests
# and lints; this workspace builds and tests the editor, the hydrated frontend and the hydrated
# psxed-project (its tests read the projects/ and assets/ here).
# Every feature except the emulator's `devkit-ram`: that build is interpreter-only and the frontend
# refuses to compile it together with the default `native-jit` tier.
CHECK_FEATURES := emulator-core/trace-cop2,emulator-core/trace-mmio,emulator-core/verify-busclock,psxed-audio/pack,psoxide-emulator/editor,psoxide-emulator/editor-preview-benchmark,psoxide-emulator/mcp

check:
	cargo check $(CARGO_FLAGS) --workspace --features $(CHECK_FEATURES)

# The editor's own tests: its UI, its MCP server, the modules it adds to the
# frontend, and psxed-project (an SDK crate whose fixtures are this
# repository's levels). The SDK's and the emulator's other crates are tested
# in their own repositories; `make test-all` runs them here as well, which is
# worth doing after a pin change.
EDITOR_FRONTEND_TESTS := editor_preview editor_textures editor_assets embedded_playtest playtest_disc
# The MCP screenshot tests render through the editor executable, so it is
# built first (the features `make run-live` uses, so the two share a build).
#
# SLOW_SDK_TESTS are left to `make test-all`: that one cooks every project
# under projects/ in turn, scratch ones included, and alone takes longer than
# everything else here together.
SLOW_SDK_TESTS := every_reference_projects_records_survive_the_chunk
test:
	cargo build -p psoxide-emulator --features editor,mcp
	cargo test -p psxed-ui -p psxed-mcp -p psxed-project -- $(addprefix --skip ,$(SLOW_SDK_TESTS))
	cargo test -p psoxide-emulator --features editor -- $(EDITOR_FRONTEND_TESTS)

test-all:
	cargo test --workspace --features psoxide-emulator/editor

# The quick gate for a change to the editor's UI crate alone: clippy on the
# editor crates and the UI suite. Run check, lint and test before landing.
quick:
	cargo clippy -p psxed-ui -p psxed-mcp --all-targets --all-features -- -D warnings
	cargo test -p psxed-ui --lib

canaries:
	cargo test --workspace --features psoxide-emulator/editor -- --ignored

# The editor-owned frontend modules sit under the hydrated emulator frontend,
# which marks them `#[rustfmt::skip]` (its own repository cannot see them), so
# `cargo fmt --all` never reaches these files; format them directly.
FRONTEND_EDITOR_RS := $(addprefix emu/crates/frontend/src/,editor_assets.rs editor_preview.rs editor_textures.rs embedded_playtest.rs playtest_disc.rs)

# Only the files this repository owns: `cargo fmt --all` would also reach the hydrated SDK, engine
# and content crates, which are formatted by their own repository.
EDITOR_RS := $(shell find editor/crates -name '*.rs' -not -path '*/target/*')

fmt:
	rustfmt --edition 2021 $(EDITOR_RS) $(FRONTEND_EDITOR_RS)

fmt-check:
	rustfmt --edition 2021 --check $(EDITOR_RS) $(FRONTEND_EDITOR_RS)

lint:
	$(PSOXIDE_DEV) lint-policy-guard
	$(PSOXIDE_DEV) runtime-numeric-guard
	# The editor crates only: the hydrated SDK and emulator crates are linted in their own
	# repositories.
	cargo clippy -p psxed-ui -p psxed-mcp --all-targets --all-features -- -D warnings

lint-policy-guard:
	$(PSOXIDE_DEV) lint-policy-guard

runtime-numeric-guard:
	$(PSOXIDE_DEV) runtime-numeric-guard

clean: clean-guest-stage
	cargo clean
	rm -rf build

# Drop the canonical guest staging tree. It lives outside the repository and
# is shared by every checkout, so a plain `rm -rf build` would leave it behind.
clean-guest-stage:
	rm -rf $(GUEST_STAGE_ROOT)

# Milestone-C regression suite - every SDK example side-loaded into
# the emulator, multi-signal state pinned. Depends on `examples` so
# every .exe referenced by the tests exists before we run them; the
# tests themselves skip gracefully when an .exe is missing, but
# gating on `examples` here surfaces build breaks up-front.
test-sdk: examples
	cd emu && cargo test -p emulator-core --release --test sdk_milestones -- --ignored --nocapture

# --- SDK examples ---------------------------------------------------------

# Engine examples, the hardware-test suite build and discs, psxed and assets come from the SDK
# (tools/engine-examples.mk, hydrated by make bootstrap).
-include tools/engine-examples.mk

PSX_TARGET := mipsel-sony-psx
EXAMPLE_TARGET_DIR := $(CURDIR)/build/examples
EXAMPLE_OUT := build/examples/$(PSX_TARGET)/release
PSX_BUILD_FLAGS := --target $(PSX_TARGET) -Zjson-target-spec -Zbuild-std=core -Zbuild-std-features=compiler-builtins-mem
EDITOR_PLAYTEST_PSX_BUILD_FLAGS := --target $(PSX_TARGET) -Zjson-target-spec -Zbuild-std=core,alloc -Zbuild-std-features=compiler-builtins-mem
SDK_EXAMPLE_CARGO_ENV := CARGO_TARGET_DIR="$(EXAMPLE_TARGET_DIR)" RUSTFLAGS="-Cllvm-args=-disable-mips-df-backward-search -Clink-arg=-T../../psoxide.ld -Clink-arg=--oformat=binary"
ENGINE_EXAMPLE_CARGO_ENV := CARGO_TARGET_DIR="$(EXAMPLE_TARGET_DIR)" RUSTFLAGS="-Cllvm-args=-disable-mips-df-backward-search -Clink-arg=-T../../../sdk/psoxide.ld -Clink-arg=--oformat=binary"
# The editor-playtest guest builds through tools/build_guest_staged.sh, which
# owns its own RUSTFLAGS and target dir so the artifact is reproducible from
# any checkout path.
EDITOR_PLAYTEST_GENERATED_FROM_MKISOPSX := ../../engine/examples/editor-playtest/generated
# One `--xa-file` per cooked XA music file. `cook-playtest` writes xa_music.txt
# (path, tab, sector per file); the files go after UI.PAK, where the cooked
# MUSIC_TRACKS table expects them, so mkisopsx prints the sector each lands on.
# Expanded by the recipe's shell, after the cook has run. Empty without music.
XA_MUSIC_FLAGS = $$(awk -F'\t' '$$1 !~ /^\#/ && NF { print "--xa-file " $$1 }' $(EDITOR_PLAYTEST_GENERATED_FROM_MKISOPSX)/xa_music.txt 2>/dev/null)
CDDA_DEMO_TRACK ?= assets/audio/cdda/GONCHAROV.track02.cdda
# Reconstructed from the CD-DA track on demand rather than tracked: the .cdda
# already holds the identical PCM, so committing both cost 39 MB for one song.
GONCHAROV_WAV ?= build/audio/GONCHAROV.wav
MAGIKAAAAARP_PONG_TRACK ?= assets/audio/cdda/GONCHAROV.track02.cdda
MAGIKAAAAARP_PONG_SPECTRUM := engine/examples/game-magikaaaaaarp-pong/assets/goncharov_spectrum_16x30hz.bin
# Keep the historical output stem and ISO identity for preburn comparisons,
# but cook the current grid-authored Cortex project.
CORTEX_IGNITION_V1_NAME ?= cortex_v1
CORTEX_IGNITION_V1_VOLUME ?= CORTEX_V1
CORTEX_IGNITION_V1_PROJECT ?= projects/default
CORTEX_IGNITION_V1_CUE ?= $(CORTEX_IGNITION_V1_PROJECT)/baked/$(CORTEX_IGNITION_V1_NAME).cue
CORTEX_IGNITION_V1_BIN ?= $(CORTEX_IGNITION_V1_PROJECT)/baked/$(CORTEX_IGNITION_V1_NAME).bin
CORTEX_IGNITION_V1_PREBURN_OUT ?= build/preburn/$(CORTEX_IGNITION_V1_NAME)
# The streaming guard asserts that room streaming actually moved CD bytes, so
# the internal run has to REACH GAMEPLAY. At 90 visual frames it halted about
# three seconds in, still on the intro, and the guard failed with
# "no room stream requests observed" -- a stale budget reading as a defect.
# cortex_v1 reaches gameplay around visual frame 290.
CORTEX_IGNITION_V1_PREBURN_VISUAL_FRAMES ?= 900
CORTEX_IGNITION_V1_PREBURN_GUEST_FRAMES ?= 2400
CORTEX_IGNITION_V1_PREBURN_STEPS ?= 1200000000
CORTEX_IGNITION_V1_PREBURN_AUDIO_SECONDS ?= 6
CORTEX_IGNITION_V1_PREBURN_AUDIO_MIN_PEAK ?= 256
CORTEX_IGNITION_V1_PREBURN_FEATURES ?= cd-stream-bench emulator-telemetry
# Confirms through the intro and menu on the current boot flow. Edge-triggered,
# so several spaced pulses beat one long hold.
CORTEX_IGNITION_V1_PREBURN_PAD_PULSES ?= 0x4000@60+16,0x4000@120+16,0x4000@180+16,0x4000@240+16,0x4000@300+16
CORTEX_IGNITION_V1_PREBURN_INTERNAL_DISC_DIR ?= $(CORTEX_IGNITION_V1_PREBURN_OUT)/internal-disc
CORTEX_IGNITION_V1_PREBURN_INTERNAL_CUE ?= $(CORTEX_IGNITION_V1_PREBURN_INTERNAL_DISC_DIR)/$(CORTEX_IGNITION_V1_NAME).cue
CORTEX_IGNITION_V1_PREBURN_INTERNAL_BIN ?= $(CORTEX_IGNITION_V1_PREBURN_INTERNAL_DISC_DIR)/$(CORTEX_IGNITION_V1_NAME).bin
CORTEX_IGNITION_V1_BRINGUP_REPORT ?= $(CORTEX_IGNITION_V1_PREBURN_OUT)/BRINGUP_REPORT.md
PSOXIDE_DEV ?= cargo run --manifest-path tools/psoxide-dev/Cargo.toml --release --
PSOXIDE_HWTEST ?= cargo run -q --manifest-path tools/psoxide-hwtest/Cargo.toml --release --
PROFILE_DEMO3_FRAMES ?= 60
PROFILE_DEMO3_STEPS ?= 120000000
PROFILE_DEMO3_HW ?= /tmp/psoxide-demo3-hw-$(PROFILE_DEMO3_FRAMES).ppm
PROFILE_DEMO3_FORWARD_FRAMES ?= 240
PROFILE_DEMO3_FORWARD_STEPS ?= 480000000
PROFILE_DEMO3_FORWARD_HW ?= /tmp/psoxide-demo3-forward-hw-$(PROFILE_DEMO3_FORWARD_FRAMES).ppm
PROFILE_DEMO3_PACED20_VISUAL_FRAMES ?= 60
PROFILE_DEMO3_PACED20_GUEST_FRAMES ?= 720
PROFILE_DEMO3_PACED20_STEPS ?= 360000000
PROFILE_DEMO3_PACED20_HW ?= /tmp/psoxide-demo3-paced20-hw-$(PROFILE_DEMO3_PACED20_VISUAL_FRAMES).ppm
PROFILE_DEMO3_PACED20_FORWARD_VISUAL_FRAMES ?= 80
PROFILE_DEMO3_PACED20_FORWARD_GUEST_FRAMES ?= 1200
PROFILE_DEMO3_PACED20_FORWARD_STEPS ?= 480000000
PROFILE_DEMO3_PACED20_FORWARD_HW ?= /tmp/psoxide-demo3-paced20-forward-hw-$(PROFILE_DEMO3_PACED20_FORWARD_VISUAL_FRAMES).ppm
PROFILE_DEMO3_DISC_STREAM_VISUAL_FRAMES ?= 60
PROFILE_DEMO3_DISC_STREAM_GUEST_FRAMES ?= 720
PROFILE_DEMO3_DISC_STREAM_STEPS ?= 360000000
PROFILE_DEMO3_DISC_STREAM_HW ?= /tmp/psoxide-demo3-disc-stream-hw.ppm
PROFILE_DEMO3_DISC_STREAM_FORWARD_VISUAL_FRAMES ?= 80
PROFILE_DEMO3_DISC_STREAM_FORWARD_GUEST_FRAMES ?= 1200
PROFILE_DEMO3_DISC_STREAM_FORWARD_STEPS ?= 600000000
PROFILE_DEMO3_DISC_STREAM_FORWARD_HW ?= /tmp/psoxide-demo3-disc-stream-forward-hw.ppm
PROFILE_DEMO3_PROJECT ?= projects/default/project.ron
# Warp probe: read-only measurement of predicted affine texture error against
# what the depth-band subdivision rule actually decided, on real content.
# See docs/texture-warping-2026-07-27.md.
WARP_PROBE_PROJECT ?= projects/default/project.ron
# Drop room-surface-profile for a clean A/B of stage timings: its per-stage
# cycle counters are themselves ~30% of room_surface_draw.
WARP_PROBE_FEATURES ?= cd-stream-bench room-surface-profile emulator-telemetry
WARP_PROBE_GUEST_FRAMES ?= 1200
WARP_PROBE_STEPS ?= 600000000
WARP_PROBE_LOG ?= /tmp/psoxide-warp-probe.csv
WARP_PROBE_HW ?= /tmp/psoxide-warp-probe-hw.ppm

PROFILE_DEMO7_CAMERA_SWEEP_VISUAL_FRAMES ?= 240
PROFILE_DEMO7_CAMERA_SWEEP_GUEST_FRAMES ?= 1600
PROFILE_DEMO7_CAMERA_SWEEP_STEPS ?= 600000000
PROFILE_DEMO7_CAMERA_SWEEP_HW ?= /tmp/psoxide-demo7-camera-sweep-hw.ppm
PROFILE_DEMO7_CAMERA_SWEEP_HASH_LOG ?= /tmp/psoxide-demo7-camera-sweep-visual.csv
PROFILE_DEMO7_PROJECT ?= projects/mantis/project.ron
DATA_DISC_EXAMPLES := \
	hello-tri hello-input hello-ot hello-tex hello-gte hello-audio \
	hello-memcard hello-i64probe hello-memprobe
PUBLIC_EXAMPLE_DISCS := $(addsuffix -disc,$(DATA_DISC_EXAMPLES)) hello-cdda-disc hello-pack-disc $(ENGINE_EXAMPLE_DISCS)

define build_data_disc
$(1)-disc: $(1)
	cd tools/mkisopsx && cargo run --release -- \
		--exe ../../$$(EXAMPLE_OUT)/$(1).exe \
		--out ../../$$(EXAMPLE_OUT)/$(1).bin \
		--volume PSOXIDE
endef

hello-tri:
	cd sdk/examples/hello-tri && $(SDK_EXAMPLE_CARGO_ENV) cargo build --release $(PSX_BUILD_FLAGS)

hello-input:
	cd sdk/examples/hello-input && $(SDK_EXAMPLE_CARGO_ENV) cargo build --release $(PSX_BUILD_FLAGS)

# Non-destructive memory-card hardware diagnostic (full scan + confirmed
# write/read/power-cycle persistence test).
hello-memcard:
	cd sdk/examples/hello-memcard && PSX_GATE_PROGRAM=hello-memcard $(SDK_EXAMPLE_CARGO_ENV) cargo build --release $(PSX_BUILD_FLAGS)
	cp $(EXAMPLE_OUT)/hello-memcard.exe emu/crates/frontend/assets/examples/hello-memcard.exe

# Software 64-bit integer correctness probe (signed __divdi3 is broken on-target;
# unsigned works -- see the example's docs).
hello-i64probe:
	cd sdk/examples/hello-i64probe && $(SDK_EXAMPLE_CARGO_ENV) cargo build --release $(PSX_BUILD_FLAGS)

# psx-rt memcpy/memset/memcmp correctness probe (every size and alignment pair
# against a reference loop; TTY prints MEMPROBE PASS / FAIL).
hello-memprobe:
	cd sdk/examples/hello-memprobe && $(SDK_EXAMPLE_CARGO_ENV) cargo build --release $(PSX_BUILD_FLAGS)

# psx-pack CD-streaming smoke test: SectorReader + load_chunk stream WORLD.PAK
# chunks off the disc (table straddle, FNV checksums, HLZC decompression).
hello-pack:
	cd sdk/examples/hello-pack && $(SDK_EXAMPLE_CARGO_ENV) cargo build --release $(PSX_BUILD_FLAGS)

HELLO_PACK_FIXTURE_DIR := build/hello-pack-fixture
HELLO_PACK_STEPS ?= 400000000
HELLO_PACK_HW ?= /tmp/hello-pack.ppm
HELLO_PACK_LOG ?= /tmp/hello-pack-run.log

# 86 room_<id>.psxc chunks so the pack table spans two sectors (entry 84
# straddles the boundary); ids 84/85 carry the patterns the guest verifies.
hello-pack-fixture:
	python3 tools/hello_pack_fixture.py $(HELLO_PACK_FIXTURE_DIR)

hello-pack-disc: hello-pack hello-pack-fixture
	cd tools/mkisopsx && cargo run --release -- \
		--exe ../../$(EXAMPLE_OUT)/hello-pack.exe \
		--out ../../$(EXAMPLE_OUT)/hello-pack.bin \
		--volume PSOXIDE \
		--world-pack-rooms-dir ../../$(HELLO_PACK_FIXTURE_DIR) \
		--world-pack-compress-rooms

# Headless end-to-end check: boot the disc, let the guest stream + verify the
# fixture chunks, then assert its TTY verdict (the dump shows the banner too).
# Homebrew launches use the built-in runtime and print guest TTY to stdout.
verify-hello-pack: hello-pack-disc
	cd emu && cargo run -p psoxide-emulator --features editor --release -- launch \
		--path ../$(EXAMPLE_OUT)/hello-pack.cue \
		--embedded-playtest \
		--steps $(HELLO_PACK_STEPS) \
		--dump-hw $(HELLO_PACK_HW) \
		--dump-hash | tee $(HELLO_PACK_LOG)
	grep -q "hello-pack: ALL PASS" $(HELLO_PACK_LOG)

hello-ot:
	cd sdk/examples/hello-ot && $(SDK_EXAMPLE_CARGO_ENV) cargo build --release $(PSX_BUILD_FLAGS)

hello-tex: assets
	cd sdk/examples/hello-tex && $(SDK_EXAMPLE_CARGO_ENV) cargo build --release $(PSX_BUILD_FLAGS)

hello-gte:
	cd sdk/examples/hello-gte && $(SDK_EXAMPLE_CARGO_ENV) cargo build --release $(PSX_BUILD_FLAGS)

hello-audio:
	cd sdk/examples/hello-audio && $(SDK_EXAMPLE_CARGO_ENV) cargo build --release $(PSX_BUILD_FLAGS)

hello-cdda:
	cd sdk/examples/hello-cdda && $(SDK_EXAMPLE_CARGO_ENV) cargo build --release $(PSX_BUILD_FLAGS)

hello-cdda-disc: hello-cdda
	cd tools/mkisopsx && cargo run --release -- \
		--exe ../../$(EXAMPLE_OUT)/hello-cdda.exe \
		--out ../../$(EXAMPLE_OUT)/hello-cdda.bin \
		--volume PSOXIDE \
		--cdda-track ../../$(CDDA_DEMO_TRACK)

# CD-DA + data-read contention conformance probe. The guest plays a CD-DA
# track, then issues the engine's exact read path (ReadN with no Pause/Stop)
# and records which CD-ROM IRQ the controller produces.
cdda-read-contention:
	cd sdk/examples/cdda-read-contention && $(SDK_EXAMPLE_CARGO_ENV) cargo build --release $(PSX_BUILD_FLAGS)

cdda-read-contention-disc: cdda-read-contention
	cd tools/mkisopsx && cargo run --release -- \
		--exe ../../$(EXAMPLE_OUT)/cdda-read-contention.exe \
		--out ../../$(EXAMPLE_OUT)/cdda-read-contention.bin \
		--volume PSOXIDE \
		--cdda-track ../../$(CDDA_DEMO_TRACK)

# --- hardware-test pipeline ----------------------------------------------
# v2.0 and later are ONE linear run. The disc boots into a five-row menu; row 0 is
# "RUN HARDWARE TEST". `make hwtest-run` boots it headless, presses CROSS once
# on that row, lets the run finish and mirrors every PX8 page to the TTY.
HWTEST_LOG   := build/hwtest-run.log
HWTEST_WAV   := build/hwtest-run.wav
# Baselines are named by SUITE version, not by date: the suite version is what
# determines whether two captures are comparable, and re-baselining the same
# version should overwrite rather than accumulate files. The capture date lives
# in the file header.
HWTEST_SUITE := $(shell sed -n 's/^const SUITE_VERSION: &str = "HWTEST v\(.*\)";/\1/p' engine/examples/hardware-tests/src/main.rs)
# docs/hardware-refs is hydrated from the SDK (components.lock.json); a re-baseline lands there.
HWTEST_BASELINE := docs/hardware-refs/px8-emulator-v$(HWTEST_SUITE).txt
# The run completes well inside this; the rest is the capture pages being on
# show, which is where the silence check listens.
HWTEST_STEPS := 12000000000

# Always run a source-built emulator: `cargo run` guarantees that. Side-loads
# the EXE (the HLE entry path the guest's TTY output depends on) while mounting
# the CUE with --disc, because the CD steps need a disc in the drive. One CROSS
# pulse is the only input.
hwtest-run: hardware-tests-disc
	@mkdir -p $(dir $(HWTEST_LOG))
	cd emu && cargo run -q -p psoxide-emulator --features editor --release -- launch \
		--path ../$(EXAMPLE_OUT)/hardware-tests.exe \
		--disc ../$(EXAMPLE_OUT)/hardware-tests.cue \
		--steps $(HWTEST_STEPS) --pad-pulses '0x4000@25+3' \
		--dump-audio ../$(HWTEST_WAV) > ../$(HWTEST_LOG)
	@$(PSOXIDE_HWTEST) report $(HWTEST_LOG) > /dev/null || { \
		echo "hwtest-run: incomplete capture (raise HWTEST_STEPS?)"; exit 2; }
	@grep -q 'run complete, every area clean, silent' $(HWTEST_LOG) || { \
		echo "hwtest-run: the run did not finish clean and silent; see $(HWTEST_LOG)"; exit 2; }
	@echo "captured $$(grep -c 'px8' $(HWTEST_LOG)) PX8 page line(s) -> $(HWTEST_LOG)"

# CI gate: any observation or warm-record minimum that moves against the
# emulator baseline fails the build and is named in the output; the silence of
# the capture pages is checked on the audio the emulator dumped.
hwtest-diff: hwtest-verify-code hwtest-run
	$(PSOXIDE_HWTEST) report --baseline $(HWTEST_BASELINE) \
		--layout-immune-timing-only --fail-on-change $(HWTEST_LOG)
	$(PSOXIDE_HWTEST) check-silence $(HWTEST_WAV)

# THE command for a recording or a page file: decode it (a video goes through
# the QR extractor first) and diff it against the last silicon baselines.
#   make hwtest-compare INPUT=~/Movies/run.mov
#   make hwtest-compare            (the emulator run, build/hwtest-run.log)
# It names regressions against silicon (conformance verdicts that changed or
# failed, area handoffs that are not clean, noise at the capture pages) and,
# for an emulator capture, the records the emulator still gets wrong.
INPUT ?= $(HWTEST_LOG)
hwtest-compare:
	$(PSOXIDE_HWTEST) compare "$(INPUT)"

# Deliberate re-baseline of the emulator. Review hwtest-diff output BEFORE
# running this: it pins whatever the emulator does today.
hwtest-baseline: hwtest-run
	@$(PSOXIDE_HWTEST) emulator-baseline $(HWTEST_LOG) \
		--git "$$(git describe --always --dirty)" \
		--exe-sha "$$(shasum -a 256 $(EXAMPLE_OUT)/hardware-tests.exe | cut -c1-16)" \
		--steps $(HWTEST_STEPS) > $(HWTEST_BASELINE)
	@echo "re-baselined $(HWTEST_BASELINE)"

$(foreach example,$(DATA_DISC_EXAMPLES),$(eval $(call build_data_disc,$(example))))

# Cook a project into editor-playtest/generated/. With no
# arguments cooks the embedded starter project; pass
# `PROJECT=<path/to/project.ron>` to cook a specific one.
# This target is **destructive** for ignored cooked outputs:
# it overwrites the cooked manifest/assets in generated/.
# Don't run it after the editor's Play action unless you want
# the editor's output replaced.
cook-playtest:
	cargo run --release -p psxed-project --bin cook-playtest -- "$(PROJECT)"

# Build the editor-playtest example against whatever is in
# `generated/level_manifest.cooked.rs` if present, otherwise
# the tracked placeholder. Does NOT recook - that's the editor's
# job (or `make cook-playtest` if you want the starter). The playtest runtime is
# streaming-only, so the default build includes the CD streaming reader.
# Canonical guest staging root; tools/build_guest_staged.sh owns it and
# PSOXIDE_GUEST_STAGE_ROOT overrides it there. Declared here so `make clean`
# can drop it.
GUEST_STAGE_ROOT ?= /tmp/psoxide-psx-guest-v1
EDITOR_PLAYTEST_FEATURES ?= cd-stream-bench
EDITOR_PLAYTEST_CARGO_FEATURE_FLAGS ?= --features "$(EDITOR_PLAYTEST_FEATURES)"
EDITOR_PLAYTEST_HARDWARE_FEATURES ?= cd-stream-bench ot-2048

build-editor-playtest:
	sh tools/build_guest_staged.sh $(EDITOR_PLAYTEST_PSX_BUILD_FLAGS) $(EDITOR_PLAYTEST_CARGO_FEATURE_FLAGS)

# Regenerate a project's I-cache link order: LINK_ORDER_PROJECT=projects/<name>.
# The project's link-order/tapes.txt names the build features ("features <list>") and one
# replay per line ("<tape> <first route tick> <stop poll>", the tape relative to link-order/,
# the tick after boot and loading). This builds the project's disc in plain link order, replays
# every tape with a count for every instruction word and a fetch trace (the order the code ran),
# and writes the project's link-order.layout, which every later build of the project is ordered
# from (SDK tools/psoxide-pgo/README.md, "Link order for editor projects" and "search"). The counts
# give psoxide-pgo layout's greedy placement; psoxide-pgo search starts from it, moves functions
# until the I-cache model's refill stalls over the traced tapes stop falling, and records the
# placement it found in the layout. Run it when a build warns that the layout no longer binds
# (a change to the placed code or to the size of the code ahead of it). The frontend is built here
# unless LINK_ORDER_FRONTEND names one. LINK_ORDER_SEARCH_PASSES=0 keeps the greedy placement.
LINK_ORDER_FRONTEND ?=
# Honor the old greedy-only switch without turning 600 random rounds into 600 passes.
LINK_ORDER_SEARCH_PASSES ?= $(if $(filter 0,$(LINK_ORDER_SEARCH_ROUNDS)),0,4)
link-order:
	@test -n "$(LINK_ORDER_PROJECT)" || { echo "usage: make link-order LINK_ORDER_PROJECT=projects/<name>" >&2; exit 2; }
	@set -eu; \
	project="$$(cd "$(LINK_ORDER_PROJECT)" && pwd)"; \
	spec="$$project/link-order/tapes.txt"; \
	test -f "$$spec" || { echo "no $$spec" >&2; exit 2; }; \
	frontend="$(LINK_ORDER_FRONTEND)"; \
	if [ -z "$$frontend" ]; then \
		cargo build -q --release -p psoxide-emulator --features editor; \
		frontend="$${CARGO_TARGET_DIR:-$(CURDIR)/target}/release/psoxide-emulator"; \
	fi; \
	work="$$(mktemp -d)"; \
	features="$$(sed -n 's/^features //p' "$$spec")"; \
	echo "[link-order] plain-order build of $$project (features: $$features)"; \
	PSOXIDE_GUEST_LAYOUT=off EDITOR_PLAYTEST_FEATURES="$$features" \
		"$$frontend" build-project-disc --project "$$project" > "$$work/build.log" 2>&1 || { tail -20 "$$work/build.log" >&2; exit 1; }; \
	cue="$$(tail -1 "$$work/build.log")"; \
	cp "$(EXAMPLE_OUT)/editor-playtest.exe" "$$work/image.exe"; \
	cp "$${PSOXIDE_GUEST_LINK_MAP:-$${PSOXIDE_GUEST_STAGE_ROOT:-$(GUEST_STAGE_ROOT)}/editor-playtest.map}" "$$work/link.map"; \
	grep -v '^features \|^#\|^$$' "$$spec" | while read -r tape tick polls; do \
		echo "[link-order] replay $$tape from route tick $$tick to poll $$polls"; \
		"$$frontend" launch --path "$$cue" --embedded-playtest --input-tape "$$project/link-order/$$tape" \
			--stop-at-poll "$$polls" --steps 40000000000 --pc-log-words \
			--pc-line-log "$$work/$$tape.words" --pc-line-start-route-tick "$$tick" \
			--fetch-trace-log "$$work/$$tape.trace" --fetch-trace-start-route-tick "$$tick" \
			> "$$work/$$tape.log" 2>&1; \
	done; \
	cargo run -q --release --locked -p psoxide-pgo -- layout "$$work/link.map" "$$work/image.exe" \
		"$$work"/*.words "$$work/greedy.layout"; \
	if [ "$(LINK_ORDER_SEARCH_PASSES)" = 0 ]; then \
		cp "$$work/greedy.layout" "$$project/link-order.layout"; \
	else \
		set --; \
		for trace in "$$work"/*.trace; do \
			set -- "$$@" --trace "$$(basename "$$trace" .trace)" "$$work/link.map" "$$work/image.exe" "$$trace"; \
		done; \
		echo "[link-order] conflict search, $(LINK_ORDER_SEARCH_PASSES) passes"; \
		cargo run -q --release --locked -p psoxide-pgo -- search "$$work/greedy.layout" \
			"$$work/link.map" "$$work/image.exe" "$(CURDIR)/sdk/psoxide.ld" \
			"$$project/link-order.layout" "$$@" --start greedy \
			--passes $(LINK_ORDER_SEARCH_PASSES) > "$$work/search.log" 2>&1 \
			|| { tail -20 "$$work/search.log" >&2; exit 1; }; \
		tail -8 "$$work/search.log"; \
	fi; \
	rm -rf "$$work"; \
	echo "[link-order] wrote $$project/link-order.layout"

profile-demo3:
	$(MAKE) profile-demo3-disc-stream PROFILE_DEMO3_DISC_STREAM_HW=$(PROFILE_DEMO3_HW)

profile-demo3-forward:
	$(MAKE) profile-demo3-disc-stream-forward PROFILE_DEMO3_DISC_STREAM_FORWARD_HW=$(PROFILE_DEMO3_FORWARD_HW)

profile-demo3-paced20:
	$(MAKE) profile-demo3-disc-stream PROFILE_DEMO3_DISC_STREAM_HW=$(PROFILE_DEMO3_PACED20_HW)

profile-demo3-paced20-forward:
	$(MAKE) profile-demo3-disc-stream-forward PROFILE_DEMO3_DISC_STREAM_FORWARD_HW=$(PROFILE_DEMO3_PACED20_FORWARD_HW)

profile-demo3-disc-stream:
	$(MAKE) cook-playtest PROJECT=$(PROFILE_DEMO3_PROJECT)
	$(MAKE) build-editor-playtest
	cd tools/mkisopsx && cargo run --release -- \
		--exe ../../$(EXAMPLE_OUT)/editor-playtest.exe \
		--out ../../$(EXAMPLE_OUT)/editor-playtest.bin \
		--volume PSOXIDE \
		--cdtest-sectors 32 \
		--world-pack-rooms-dir ../../engine/examples/editor-playtest/generated/stream_chunks \
		--world-pack-order-file ../../engine/examples/editor-playtest/generated/world_pack_order.txt \
		--ui-pack-dir ../../engine/examples/editor-playtest/generated/ui_stream_chunks \
		--ui-pack-order-file ../../engine/examples/editor-playtest/generated/ui_pack_order.txt \
		$(XA_MUSIC_FLAGS)
	cd emu && cargo run -p psoxide-emulator --features editor --release -- launch \
		--path ../$(EXAMPLE_OUT)/editor-playtest.cue \
		--embedded-playtest \
		--guest-visual-frames $(PROFILE_DEMO3_DISC_STREAM_VISUAL_FRAMES) \
		--guest-frames $(PROFILE_DEMO3_DISC_STREAM_GUEST_FRAMES) \
		--steps $(PROFILE_DEMO3_DISC_STREAM_STEPS) \
		--dump-hw $(PROFILE_DEMO3_DISC_STREAM_HW) \
		--dump-hash \
		--dump-guest-profile

profile-demo3-disc-stream-forward:
	$(MAKE) cook-playtest PROJECT=$(PROFILE_DEMO3_PROJECT)
	$(MAKE) build-editor-playtest
	cd tools/mkisopsx && cargo run --release -- \
		--exe ../../$(EXAMPLE_OUT)/editor-playtest.exe \
		--out ../../$(EXAMPLE_OUT)/editor-playtest.bin \
		--volume PSOXIDE \
		--cdtest-sectors 32 \
		--world-pack-rooms-dir ../../engine/examples/editor-playtest/generated/stream_chunks \
		--world-pack-order-file ../../engine/examples/editor-playtest/generated/world_pack_order.txt \
		--ui-pack-dir ../../engine/examples/editor-playtest/generated/ui_stream_chunks \
		--ui-pack-order-file ../../engine/examples/editor-playtest/generated/ui_pack_order.txt \
		$(XA_MUSIC_FLAGS)
	cd emu && cargo run -p psoxide-emulator --features editor --release -- launch \
		--path ../$(EXAMPLE_OUT)/editor-playtest.cue \
		--embedded-playtest \
		--guest-visual-frames $(PROFILE_DEMO3_DISC_STREAM_FORWARD_VISUAL_FRAMES) \
		--guest-frames $(PROFILE_DEMO3_DISC_STREAM_FORWARD_GUEST_FRAMES) \
		--steps $(PROFILE_DEMO3_DISC_STREAM_FORWARD_STEPS) \
		--hold-forward \
		--dump-hw $(PROFILE_DEMO3_DISC_STREAM_FORWARD_HW) \
		--dump-hash \
		--dump-guest-profile

profile-demo7-camera-sweep:
	$(MAKE) cook-playtest PROJECT=$(PROFILE_DEMO7_PROJECT)
	PSXO_CAMERA_SWEEP=1 PSXO_PROFILE_MODELS=1 $(MAKE) build-editor-playtest EDITOR_PLAYTEST_FEATURES="cd-stream-bench room-surface-profile"
	cd tools/mkisopsx && cargo run --release -- \
		--exe ../../$(EXAMPLE_OUT)/editor-playtest.exe \
		--out ../../$(EXAMPLE_OUT)/editor-playtest.bin \
		--volume PSOXIDE \
		--cdtest-sectors 32 \
		--world-pack-rooms-dir ../../engine/examples/editor-playtest/generated/stream_chunks \
		--world-pack-order-file ../../engine/examples/editor-playtest/generated/world_pack_order.txt \
		--ui-pack-dir ../../engine/examples/editor-playtest/generated/ui_stream_chunks \
		--ui-pack-order-file ../../engine/examples/editor-playtest/generated/ui_pack_order.txt \
		$(XA_MUSIC_FLAGS)
	cd emu && cargo run -p psoxide-emulator --features editor --release -- launch \
		--path ../$(EXAMPLE_OUT)/editor-playtest.cue \
		--embedded-playtest \
		--guest-visual-frames $(PROFILE_DEMO7_CAMERA_SWEEP_VISUAL_FRAMES) \
		--guest-frames $(PROFILE_DEMO7_CAMERA_SWEEP_GUEST_FRAMES) \
		--steps $(PROFILE_DEMO7_CAMERA_SWEEP_STEPS) \
		--dump-hw $(PROFILE_DEMO7_CAMERA_SWEEP_HW) \
		--visual-hash-log $(PROFILE_DEMO7_CAMERA_SWEEP_HASH_LOG) \
		--visual-hash-interval 30 \
		--dump-hash \
		--dump-guest-profile

# Read-only: changes no geometry, emits counters only. Answers whether the
# closed-form warp criterion would actually cut primitives on real rooms, or
# whether cortex's content happens to make the depth-band rule good enough.
probe-warp:
	$(MAKE) cook-playtest PROJECT=$(WARP_PROBE_PROJECT)
	$(MAKE) build-editor-playtest EDITOR_PLAYTEST_FEATURES="$(WARP_PROBE_FEATURES)"
	cd tools/mkisopsx && cargo run --release -- \
		--exe ../../$(EXAMPLE_OUT)/editor-playtest.exe \
		--out ../../$(EXAMPLE_OUT)/editor-playtest.bin \
		--volume PSOXIDE \
		--cdtest-sectors 32 \
		--world-pack-rooms-dir ../../engine/examples/editor-playtest/generated/stream_chunks \
		--world-pack-order-file ../../engine/examples/editor-playtest/generated/world_pack_order.txt \
		--ui-pack-dir ../../engine/examples/editor-playtest/generated/ui_stream_chunks \
		--ui-pack-order-file ../../engine/examples/editor-playtest/generated/ui_pack_order.txt \
		$(XA_MUSIC_FLAGS)
	cd emu && cargo run -p psoxide-emulator --features editor --release -- launch \
		--path ../$(EXAMPLE_OUT)/editor-playtest.cue \
		--embedded-playtest \
		--guest-frames $(WARP_PROBE_GUEST_FRAMES) \
		--steps $(WARP_PROBE_STEPS) \
		--hold-forward \
		--profile-log $(WARP_PROBE_LOG) \
		--dump-hw $(WARP_PROBE_HW) \
		--dump-hash

# --- Content pipeline (host-side editor tooling) ------------------------

examples: $(PUBLIC_EXAMPLE_DISCS)
	@echo ""
	@echo "Built public example discs:"
	@find $(EXAMPLE_OUT) -maxdepth 1 -type f \( -name '*.cue' -o -name '*.bin' \) ! -name 'editor-playtest.*' -print | sort | while IFS= read -r disc; do ls -la "$$disc"; done

# Frontend disc helpers. Public examples boot from CUE/BIN so the same
# artifact can be launched in emulators or burned to CD-R.

run-tri: hello-tri-disc
	cd emu && PSOXIDE_DISC="$(CURDIR)/$(EXAMPLE_OUT)/hello-tri.cue" cargo run -p psoxide-emulator --features editor --release

run-input: hello-input-disc
	cd emu && PSOXIDE_DISC="$(CURDIR)/$(EXAMPLE_OUT)/hello-input.cue" cargo run -p psoxide-emulator --features editor --release

run-ot: hello-ot-disc
	cd emu && PSOXIDE_DISC="$(CURDIR)/$(EXAMPLE_OUT)/hello-ot.cue" cargo run -p psoxide-emulator --features editor --release

run-tex: hello-tex-disc
	cd emu && PSOXIDE_DISC="$(CURDIR)/$(EXAMPLE_OUT)/hello-tex.cue" cargo run -p psoxide-emulator --features editor --release

run-gte: hello-gte-disc
	cd emu && PSOXIDE_DISC="$(CURDIR)/$(EXAMPLE_OUT)/hello-gte.cue" cargo run -p psoxide-emulator --features editor --release

run-audio: hello-audio-disc
	cd emu && PSOXIDE_DISC="$(CURDIR)/$(EXAMPLE_OUT)/hello-audio.cue" cargo run -p psoxide-emulator --features editor --release

run-cdda: hello-cdda-disc
	cd emu && PSOXIDE_AUTORUN=1 PSOXIDE_AUDIO_TRACE=1 PSOXIDE_DISC="$(CURDIR)/$(EXAMPLE_OUT)/hello-cdda.cue" cargo run -p psoxide-emulator --features editor --release

probe-cdda-audio: hello-cdda-disc
	cd emu && PSOXIDE_EXE="$(CURDIR)/$(EXAMPLE_OUT)/hello-cdda.exe" PSOXIDE_DISC="$(CURDIR)/$(EXAMPLE_OUT)/hello-cdda.cue" cargo run -p emulator-core --example probe_cdda_wav --release

run-showcase-text: showcase-text-disc
	cd emu && PSOXIDE_DISC="$(CURDIR)/$(EXAMPLE_OUT)/showcase-text.cue" cargo run -p psoxide-emulator --features editor --release

run-game-pong: game-pong-disc
	cd emu && PSOXIDE_DISC="$(CURDIR)/$(EXAMPLE_OUT)/game-pong.cue" cargo run -p psoxide-emulator --features editor --release

run-game-magikaaaaaarp-pong: game-magikaaaaaarp-pong-disc
	cd emu && PSOXIDE_DISC="$(CURDIR)/$(EXAMPLE_OUT)/game-magikaaaaaarp-pong.cue" cargo run -p psoxide-emulator --features editor --release

probe-magikaaaaaarp-pong-audio: game-magikaaaaaarp-pong-disc
	cd emu && PSOXIDE_EXE="$(CURDIR)/$(EXAMPLE_OUT)/game-magikaaaaaarp-pong.exe" PSOXIDE_DISC="$(CURDIR)/$(EXAMPLE_OUT)/game-magikaaaaaarp-pong.cue" PSOXIDE_WAV=/tmp/psoxide_magikaaaaaarp_pong.wav PSOXIDE_AUDIO_SECONDS=6 cargo run -p emulator-core --example probe_cdda_wav --release

cortex-ignition-v1-project-disc:
	cd emu && cargo run -p psoxide-emulator --features editor --release -- build-project-disc --project ../$(CORTEX_IGNITION_V1_PROJECT)

cortex-ignition-v1-project-disc-boot-trace:
	cd emu && EDITOR_PLAYTEST_FEATURES='cd-stream-bench boot-trace' cargo run -p psoxide-emulator --features editor --release -- build-project-disc --project ../$(CORTEX_IGNITION_V1_PROJECT)

cortex-ignition-v1-hardware-diagnostic-disc:
	cd emu && EDITOR_PLAYTEST_CARGO_FEATURE_FLAGS='--no-default-features --features "$(EDITOR_PLAYTEST_HARDWARE_FEATURES) hardware-boot-visual"' cargo run -p psoxide-emulator --features editor --release -- build-project-disc --project ../$(CORTEX_IGNITION_V1_PROJECT)

cortex-ignition-v1-preburn-local: cortex-ignition-v1-preburn-struct cortex-ignition-v1-preburn-disc-reads cortex-ignition-v1-preburn-internal cortex-ignition-v1-preburn-cdda-audio cortex-ignition-v1-preburn-streaming-guard
	@echo "cortex_ignition_v1 pre-burn local checks complete -> $(CORTEX_IGNITION_V1_PREBURN_OUT)"

cortex-ignition-v1-preburn-struct: cortex-ignition-v1-project-disc
	@mkdir -p $(CORTEX_IGNITION_V1_PREBURN_OUT)
	cd emu && cargo run -p psoxide-emulator --features editor --release -- preburn-check \
		--cue "$(CORTEX_IGNITION_V1_CUE)" \
		--exe "$(EXAMPLE_OUT)/editor-playtest.exe" \
		--volume $(CORTEX_IGNITION_V1_VOLUME) \
		--require-file "SYSTEM.CNF;1" \
		--require-file "PSX.EXE;1" \
		--require-file "WORLD.PAK;1" \
		--require-file "UI.PAK;1" \
		--require-audio-track \
		--forbid-exe-string "UI DRAW OK" \
		--forbid-exe-string "PRESENT OK" \
		--forbid-exe-string "RENDER BEGIN" \
		--forbid-exe-string "psx-engine:" \
		--forbid-exe-string "psx-rt:" \
		--forbid-exe-string "editor-playtest:"

cortex-ignition-v1-preburn-disc-reads: cortex-ignition-v1-project-disc
	@mkdir -p $(CORTEX_IGNITION_V1_PREBURN_OUT)
	@(cd emu && PSOXIDE_DISC="../$(CORTEX_IGNITION_V1_BIN)" \
		cargo run -p emulator-core --example verify_disc_reads --release) > "$(CORTEX_IGNITION_V1_PREBURN_OUT)/disc-reads.log" 2>&1; \
	status=$$?; cat "$(CORTEX_IGNITION_V1_PREBURN_OUT)/disc-reads.log"; exit $$status

cortex-ignition-v1-preburn-internal:
	@mkdir -p $(CORTEX_IGNITION_V1_PREBURN_OUT) $(CORTEX_IGNITION_V1_PREBURN_INTERNAL_DISC_DIR)
	cd emu && EDITOR_PLAYTEST_FEATURES='$(CORTEX_IGNITION_V1_PREBURN_FEATURES)' cargo run -p psoxide-emulator --features editor --release -- build-project-disc --project ../$(CORTEX_IGNITION_V1_PROJECT)
	@cp "$(CORTEX_IGNITION_V1_CUE)" "$(CORTEX_IGNITION_V1_PREBURN_INTERNAL_CUE)"
	@cp "$(CORTEX_IGNITION_V1_BIN)" "$(CORTEX_IGNITION_V1_PREBURN_INTERNAL_BIN)"
	@$(MAKE) cortex-ignition-v1-project-disc
	@(cd emu && cargo run -p psoxide-emulator --features editor --release -- launch \
		--path ../$(CORTEX_IGNITION_V1_PREBURN_INTERNAL_CUE) \
		--embedded-playtest \
		--pad-pulses "$(CORTEX_IGNITION_V1_PREBURN_PAD_PULSES)" \
		--guest-visual-frames $(CORTEX_IGNITION_V1_PREBURN_VISUAL_FRAMES) \
		--guest-frames $(CORTEX_IGNITION_V1_PREBURN_GUEST_FRAMES) \
		--steps $(CORTEX_IGNITION_V1_PREBURN_STEPS) \
		--dump-hw ../$(CORTEX_IGNITION_V1_PREBURN_OUT)/internal-hle.ppm \
		--dump-audio ../$(CORTEX_IGNITION_V1_PREBURN_OUT)/internal-hle.wav \
		--visual-hash-log ../$(CORTEX_IGNITION_V1_PREBURN_OUT)/visual-hashes.csv \
		--guest-hash-log ../$(CORTEX_IGNITION_V1_PREBURN_OUT)/guest-hashes.csv \
		--counter-log ../$(CORTEX_IGNITION_V1_PREBURN_OUT)/counters.csv \
		--profile-log ../$(CORTEX_IGNITION_V1_PREBURN_OUT)/profile.csv \
		--dump-hash \
		--dump-guest-profile) > "$(CORTEX_IGNITION_V1_PREBURN_OUT)/internal-hle.log" 2>&1; \
	status=$$?; cat "$(CORTEX_IGNITION_V1_PREBURN_OUT)/internal-hle.log"; exit $$status

cortex-ignition-v1-preburn-cdda-audio: cortex-ignition-v1-project-disc
	@mkdir -p $(CORTEX_IGNITION_V1_PREBURN_OUT)
	@(cd emu && PSOXIDE_EXE="../$(EXAMPLE_OUT)/editor-playtest.exe" \
		PSOXIDE_DISC="../$(CORTEX_IGNITION_V1_CUE)" \
		PSOXIDE_WAV="../$(CORTEX_IGNITION_V1_PREBURN_OUT)/cdda-probe.wav" \
		PSOXIDE_AUDIO_SECONDS="$(CORTEX_IGNITION_V1_PREBURN_AUDIO_SECONDS)" \
		PSOXIDE_MIN_PEAK="$(CORTEX_IGNITION_V1_PREBURN_AUDIO_MIN_PEAK)" \
		cargo run -p emulator-core --example probe_cdda_wav --release) > "$(CORTEX_IGNITION_V1_PREBURN_OUT)/cdda-probe.log" 2>&1; \
	status=$$?; cat "$(CORTEX_IGNITION_V1_PREBURN_OUT)/cdda-probe.log"; exit $$status

cortex-ignition-v1-bringup-report:
	$(PSOXIDE_DEV) cortex-bringup-report \
		--out "$(CURDIR)/$(CORTEX_IGNITION_V1_BRINGUP_REPORT)" \
		--preburn-dir "$(CURDIR)/$(CORTEX_IGNITION_V1_PREBURN_OUT)"

cortex-ignition-v1-burn-candidate: cortex-ignition-v1-preburn-local
	$(PSOXIDE_DEV) cortex-bringup-report \
		--out "$(CURDIR)/$(CORTEX_IGNITION_V1_BRINGUP_REPORT)" \
		--preburn-dir "$(CURDIR)/$(CORTEX_IGNITION_V1_PREBURN_OUT)" \
		--fail-on-warn
	@echo "cortex_ignition_v1 burn candidate passed -> $(CORTEX_IGNITION_V1_BRINGUP_REPORT)"

run-game-breakout: game-breakout-disc
	cd emu && PSOXIDE_DISC="$(CURDIR)/$(EXAMPLE_OUT)/game-breakout.cue" cargo run -p psoxide-emulator --features editor --release

run-game-invaders: game-invaders-disc
	cd emu && PSOXIDE_DISC="$(CURDIR)/$(EXAMPLE_OUT)/game-invaders.cue" cargo run -p psoxide-emulator --features editor --release

run-showcase-3d: showcase-3d-disc
	cd emu && PSOXIDE_DISC="$(CURDIR)/$(EXAMPLE_OUT)/showcase-3d.cue" cargo run -p psoxide-emulator --features editor --release

run-showcase-model: showcase-model-disc
	cd emu && PSOXIDE_DISC="$(CURDIR)/$(EXAMPLE_OUT)/showcase-model.cue" cargo run -p psoxide-emulator --features editor --release

run-showcase-lights: showcase-lights-disc
	cd emu && PSOXIDE_DISC="$(CURDIR)/$(EXAMPLE_OUT)/showcase-lights.cue" cargo run -p psoxide-emulator --features editor --release

run-showcase-fog: showcase-fog-disc
	cd emu && PSOXIDE_DISC="$(CURDIR)/$(EXAMPLE_OUT)/showcase-fog.cue" cargo run -p psoxide-emulator --features editor --release

run-showcase-particles: showcase-particles-disc
	cd emu && PSOXIDE_DISC="$(CURDIR)/$(EXAMPLE_OUT)/showcase-particles.cue" cargo run -p psoxide-emulator --features editor --release

run-hardware-tests: hardware-tests-disc
	cd emu && PSOXIDE_DISC="$(CURDIR)/$(EXAMPLE_OUT)/hardware-tests.cue" cargo run -p psoxide-emulator --features editor --release

run-hello-engine: hello-engine-disc
	cd emu && PSOXIDE_DISC="$(CURDIR)/$(EXAMPLE_OUT)/hello-engine.cue" cargo run -p psoxide-emulator --features editor --release

# ---------------------------------------------------------------------------
# cortex_anim: the AI-generated locomotion/attack pack on Aletha.
#
# `cortex-anim-disc` cooks the project and burns the playtest ISO. The UI-pack
# flags are NOT optional: persistent gameplay assets live in that pack, and a
# disc built without them stalls on the loading screen with zero sectors read.
#
# `cortex-anim-shots` drives the disc headlessly through the menu and fires the
# whole moveset, writing one PNG-able PPM per CORTEX_ANIM_SHOT_INTERVAL ticks.
# Gameplay starts at route tick ~480; the press script is keyed to that.
CORTEX_ANIM_PROJECT ?= projects/default/project.ron
CORTEX_ANIM_SHOT_DIR ?= /tmp/cortex-anim-shots
CORTEX_ANIM_SHOT_INTERVAL ?= 3
CORTEX_ANIM_STEPS ?= 450000000
# tick:button[:hold] -- menu, then walk, run, light (R1), heavy (R2), combo (L2).
CORTEX_ANIM_PRESS ?= 120:cross,200:cross,300:cross,420:cross,540:up:70,760:up:70,760:circle:70,980:r1:6,1150:r2:6,1430:l2:6

cortex-anim-disc:
	$(MAKE) cook-playtest PROJECT=$(CORTEX_ANIM_PROJECT)
	$(MAKE) build-editor-playtest
	cd tools/mkisopsx && cargo run --release -- \
		--exe ../../$(EXAMPLE_OUT)/editor-playtest.exe \
		--out ../../$(EXAMPLE_OUT)/editor-playtest.bin \
		--volume PSOXIDE \
		--cdtest-sectors 32 \
		--world-pack-rooms-dir $(EDITOR_PLAYTEST_GENERATED_FROM_MKISOPSX)/stream_chunks \
		--world-pack-order-file $(EDITOR_PLAYTEST_GENERATED_FROM_MKISOPSX)/world_pack_order.txt \
		--ui-pack-dir $(EDITOR_PLAYTEST_GENERATED_FROM_MKISOPSX)/ui_stream_chunks \
		--ui-pack-order-file $(EDITOR_PLAYTEST_GENERATED_FROM_MKISOPSX)/ui_pack_order.txt \
		$(XA_MUSIC_FLAGS)

cortex-anim-shots: cortex-anim-disc
	rm -rf $(CORTEX_ANIM_SHOT_DIR) && mkdir -p $(CORTEX_ANIM_SHOT_DIR)
	cd emu && cargo run -p psoxide-emulator --features editor --release -- launch \
		--path ../$(EXAMPLE_OUT)/editor-playtest.cue \
		--embedded-playtest \
		--steps $(CORTEX_ANIM_STEPS) \
		--press "$(CORTEX_ANIM_PRESS)" \
		--route-screenshot-dir $(CORTEX_ANIM_SHOT_DIR) \
		--route-screenshot-interval $(CORTEX_ANIM_SHOT_INTERVAL)
	@echo "[cortex-anim-shots] wrote $$(ls $(CORTEX_ANIM_SHOT_DIR) | wc -l | tr -d ' ') frames to $(CORTEX_ANIM_SHOT_DIR)"

# Cortex Ignition before/after benchmark: cooks + builds a copy of the 0.4b
# project (projects/default) with a linker map in a private stage root,
# runs the 64-bit symbol gate, replays the tracked whole-level tape (opening
# skip spliced in) twice and prints one benchmark row.
# CORTEX_BENCH_BASELINE=<previous out dir> prints before/after.
cortex-bench:
	sh tools/cortex_bench.sh

# Profile-guided Cortex disc: replays CORTEX_PGO_TAPE on a build with
# profiling debug info, converts the emulator's PC histogram with psoxide-pgo
# and rebuilds the project disc with that profile. The default build is
# unchanged. See the header of tools/cortex_pgo.sh for the knobs.
cortex-pgo:
	sh tools/cortex_pgo.sh

# No 64-bit integer helpers in a guest link map (project rule 2026-09-01).
guest-symbol-gate:
	sh tools/guest_symbol_gate.sh $(GUEST_LINK_MAP)

# Resolve the locked external source components before compiling anything.
.PHONY: bootstrap verify-components material-audit
# Locked components (components.lock.json) are hydrated by the SDK's Rust
# psoxide-components, built once per locked SDK revision into .tools/. It has to
# exist before Cargo can load this workspace, whose members are the hydrated
# paths; `cargo install --git` builds in its own temporary workspace, so the
# unhydrated tree does not get in the way.
SDK_REV    := $(shell sed -n '/"sdk": *{/,/"revision"/s/.*"revision": *"\([0-9a-f]*\)".*/\1/p' "$(CURDIR)/components.lock.json")
ifeq ($(SDK_REV),)
$(error no sdk revision found in "$(CURDIR)/components.lock.json")
endif
SDK_TOOLS  := $(CURDIR)/.tools/sdk-$(SDK_REV)
COMPONENTS := $(SDK_TOOLS)/bin/psoxide-components
XTASK      := $(SDK_TOOLS)/bin/xtask
# Extra psoxide-components / material-audit flags, e.g. COMPONENTS_ARGS="--source sdk=/path/to/PSoXide".
COMPONENTS_ARGS     ?=
MATERIAL_AUDIT_ARGS ?=
SDK_GIT    := https://github.com/EBonura/PSoXide

# Develop the bay format against the sibling SDK without modifying the
# locked component tree. Keep Cargo's artifacts outside the disposable tree.
CORTEX_SDK ?= $(CURDIR)/../PSoXide
.PHONY: cortex-mcp cortex-exchange cortex-link cortex-gallery cortex-cleft cortex-span cortex-sifter cortex-gallery-disc cortex-editor
cortex-mcp cortex-exchange cortex-link cortex-gallery cortex-cleft cortex-span cortex-sifter cortex-gallery-disc cortex-editor: verify-components
	@set -eu; \
	if [ "$@" = cortex-editor ]; then mkdir -p .tools/cortex; stage=$$(mktemp -d "$(CURDIR)/.tools/cortex/play.XXXXXXXX"); else stage=$$(mktemp -d "$${TMPDIR:-/tmp}/cortex-mcp.XXXXXXXX"); fi; \
	trap 'rm -rf "$$stage"' EXIT; \
	cp -R Cargo.toml Cargo.lock rust-toolchain.toml crates sdk engine emu tools "$$stage/"; \
	mkdir "$$stage/editor"; cp -R editor/crates editor/assets "$$stage/editor/"; \
	for dir in assets projects docs; do ln -s "$(CURDIR)/$$dir" "$$stage/$$dir"; done; \
	verbs=crates/psxed-project/src/grid/edit/verbs; \
	cp "$(CORTEX_SDK)/$$verbs/capture.rs" "$(CORTEX_SDK)/$$verbs/capture_tests.rs" "$$stage/$$verbs/"; \
	grid=crates/psxed-project/src/grid; \
	cp "$(CORTEX_SDK)/$$grid/room.rs" "$(CORTEX_SDK)/$$grid/leaf_tests.rs" "$(CORTEX_SDK)/$$grid/mesh_span.rs" "$(CORTEX_SDK)/$$grid/mesh_faces.rs" "$$stage/$$grid/"; \
	budget=crates/psxed-project/src/playtest; \
	cp "$(CORTEX_SDK)/$$budget/budget.rs" "$(CORTEX_SDK)/$$budget/heap_budget.rs" "$$stage/$$budget/"; \
	render=engine/crates/psx-grid/src/render; \
	for part in mod doorway select emit frustum; do cp "$(CORTEX_SDK)/$$render/$$part.rs" "$$stage/$$render/"; done; \
	export PSXED_GRID_LOD_FAR=4 PSXED_GRID_LOD_MIN_TILES=2 PSXED_GRID_LOD_JOIN=$${PSXED_GRID_LOD_JOIN:-1}; \
	for file in engine/crates/psx-grid/src/format.rs $$grid/cook/mod.rs $$grid/cook/lod.rs $$grid/cook/leaf_collision.rs $$grid/cook/panels.rs $$budget/grid_world.rs \
	    crates/psxed-project/src/scene_types.rs crates/psxed-project/src/units.rs \
	    crates/psxed-project/src/resource_types.rs $$budget/cook_props_lights.rs $$budget/cook_entities.rs engine/crates/psx-level/src/lib.rs; do \
	    cp "$(CORTEX_SDK)/$$file" "$$stage/$$file"; \
	done; \
	export CARGO_TARGET_DIR="$(CURDIR)/target" CARGO_BUILD_JOBS=3 CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0; \
	if [ "$@" = cortex-gallery-disc ]; then bash scripts/cortex-disc.sh "$$stage" "$(CORTEX_SDK)"; exit 0; fi; \
	if [ "$@" = cortex-gallery ] || [ "$@" = cortex-sifter ]; then export PSXED_GRID_LOD_PERCENT=$${PSXED_GRID_LOD_PERCENT:-70} PSXED_GRID_LOD_REPEAT=$${PSXED_GRID_LOD_REPEAT:-1} PSXED_GRID_FACE_BANDS=$${PSXED_GRID_FACE_BANDS:-0,11,19}; fi; \
	if [ "$@" = cortex-gallery ]; then (cd "$$stage" && cargo run --locked -p psxed-mcp --features traversal --example gallery); exit 0; fi; \
	if [ "$@" = cortex-sifter ]; then (cd "$$stage" && cargo run --locked -p psxed-mcp --features traversal --example sifter); exit 0; fi; \
	if [ "$@" = cortex-span ]; then (cd "$$stage" && cargo run --locked -p psxed-mcp --features traversal --example span); exit 0; fi; \
	if [ "$@" = cortex-cleft ]; then (cd "$$stage" && cargo run --locked -p psxed-mcp --features traversal --example cleft); exit 0; fi; \
	if [ "$@" = cortex-editor ]; then \
		bash scripts/cortex/editor.sh "$$stage" "$(CORTEX_SDK)"; trap - EXIT; \
		exit 0; \
	fi; \
	if [ "$@" != cortex-mcp ]; then \
		(cd "$$stage" && cargo run --locked -p psxed-mcp --example $(subst cortex-,first-,$@)); \
		exit 0; \
	fi; \
	(cd "$$stage" && cargo test --locked -p psxed-project --lib grid::edit::verbs::capture && cargo build --locked -p psxed-mcp --features traversal); \
	mkdir -p .tools/cortex; \
	cp "$$CARGO_TARGET_DIR/debug/psxed-mcp" .tools/cortex/psxed-mcp.new; \
	mv .tools/cortex/psxed-mcp.new .tools/cortex/psxed-mcp

SDK_INSTALL = cargo install --locked --git $(SDK_GIT) --rev $(SDK_REV) --root "$(SDK_TOOLS)"

bootstrap:
	@[ -x "$(COMPONENTS)" ] || $(SDK_INSTALL) psoxide-link
	"$(COMPONENTS)" --root "$(CURDIR)" $(COMPONENTS_ARGS)
verify-components:
	@[ -x "$(COMPONENTS)" ] || $(SDK_INSTALL) psoxide-link
	"$(COMPONENTS)" --root "$(CURDIR)" --check
material-audit:
	@[ -x "$(XTASK)" ] || $(SDK_INSTALL) xtask
	"$(XTASK)" material-audit --repo "$(CURDIR)" $(MATERIAL_AUDIT_ARGS)
check test test-all fmt lint run run-fast run-live run-release psxed cook-playtest build-editor-playtest: | bootstrap

.PHONY: cortex-ignition-v1-preburn-streaming-guard
cortex-ignition-v1-preburn-streaming-guard: cortex-ignition-v1-preburn-internal cortex-ignition-v1-preburn-cdda-audio
	@mkdir -p $(CORTEX_IGNITION_V1_PREBURN_OUT)
	@($(PSOXIDE_DEV) cortex-stream-guard \
		--profile "$(CURDIR)/$(CORTEX_IGNITION_V1_PREBURN_OUT)/profile.csv" \
		--cdda-log "$(CURDIR)/$(CORTEX_IGNITION_V1_PREBURN_OUT)/cdda-probe.log") > "$(CORTEX_IGNITION_V1_PREBURN_OUT)/streaming-guard.log" 2>&1; \
	status=$$?; cat "$(CORTEX_IGNITION_V1_PREBURN_OUT)/streaming-guard.log"; exit $$status


.PHONY: cortex-play
cortex-play:
	@test -x .tools/cortex/editor || { echo "Build the frontend with make cortex-editor" >&2; exit 1; }
	@test -s build/cortex-gallery/Intake.cue && test -s build/cortex-gallery/Intake.bin || { echo "Build the disc with make cortex-gallery-disc" >&2; exit 1; }
	@env -u PSOXIDE_EXE -u PSOXIDE_DISC -u PSOXIDE_AUTORUN .tools/cortex/editor --windowed --play "$(CURDIR)/build/cortex-gallery/Intake.cue"

.PHONY: cortex-motion-disc
cortex-motion-disc:
	@$(MAKE) CORTEX_MOTION=1 cortex-gallery-disc

.PHONY: cortex-motion
cortex-motion:
	@test -x .tools/cortex/editor || { echo "Build the frontend with make cortex-editor" >&2; exit 1; }
	@test -s build/cortex-motion/Intake.cue && test -s build/cortex-motion/Intake.bin || { echo "Build the disc with make cortex-motion-disc" >&2; exit 1; }
	@env -u PSOXIDE_EXE -u PSOXIDE_DISC -u PSOXIDE_AUTORUN .tools/cortex/editor --windowed --play "$(CURDIR)/build/cortex-motion/Intake.cue"

.PHONY: cortex-stride-disc
cortex-stride-disc:
	@$(MAKE) CORTEX_MOTION=1 CORTEX_STRIDE=1 cortex-gallery-disc

.PHONY: cortex-stride-profile
cortex-stride-profile:
	@python3 scripts/cortex/stride-layout.py

.PHONY: cortex-stride-train
cortex-stride-train:
	@$(MAKE) CORTEX_STRIDE_TRAIN=1 PSOXIDE_GUEST_LAYOUT=off cortex-stride-disc
	@cargo build --locked --release -p psoxide-pgo --bin psoxide-pgo
	@python3 scripts/cortex/stride-layout.py --disc-dir build/cortex-stride/training --train

.PHONY: cortex-stride
cortex-stride:
	@test -x .tools/cortex/editor || { echo "Build the frontend with make cortex-editor" >&2; exit 1; }
	@test -s build/cortex-stride/Intake.cue && test -s build/cortex-stride/Intake.bin || { echo "Build the disc with make cortex-stride-disc" >&2; exit 1; }
	@env -u PSOXIDE_EXE -u PSOXIDE_DISC -u PSOXIDE_AUTORUN .tools/cortex/editor --windowed --play "$(CURDIR)/build/cortex-stride/Intake.cue"

.PHONY: cortex-profile
cortex-profile: cortex-gallery-disc
	@bash scripts/cortex/profile.sh

.PHONY: cortex-crosscut-check
cortex-crosscut-check:
	@$(MAKE) CORTEX_CROSSCUT_CHECK=1 CORTEX_PANELS=0 cortex-gallery-disc
	@bash scripts/cortex/crosscut.sh

.PHONY: cortex-exchange-check
cortex-exchange-check:
	@$(MAKE) CORTEX_CROSSCUT_CHECK=1 CORTEX_PANELS=0 cortex-gallery-disc
	@bash scripts/cortex/crosscut.sh exchange
	@bash scripts/cortex/crosscut.sh answer
