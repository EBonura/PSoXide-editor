# Private Makefile for the traversal editor. The UI already cooked its
# in-memory document before starting build-editor-playtest. Only the
# headless export path calls cook-playtest first.
.PHONY: cook-playtest build-editor-playtest
export PSOXIDE_RUSTC := $(CURDIR)/bin/psoxide-rustc
export PSOXIDE_HAZARD_DIR := $(CURDIR)/bin
export CARGO_BUILD_JOBS ?= 3
export PSXED_GRID_LOD_JOIN ?= 1
EDITOR_PLAYTEST_FEATURES ?= cd-stream-bench
CORTEX_VISIBILITY := $(if $(filter 1,$(CORTEX_OPAQUE_SHUTTERS)),opaque-shutters,sealed-interiors)
ifeq ($(CORTEX_RISING_SHUTTERS),1)
CORTEX_VISIBILITY := rising-shutters
export PSOXIDE_GUEST_LAYOUT ?= off
endif
# The gallery profile targets the shipping guest. Diagnostics change its code.
ifneq ($(strip $(filter host-tty camera-pose-log emulator-telemetry,$(EDITOR_PLAYTEST_FEATURES)) $(filter sealed-interiors,$(CORTEX_VISIBILITY))),)
export PSOXIDE_GUEST_LAYOUT ?= off
endif
# Cleft pose logs need a smaller guest. Keep normal Play at full speed.
ifeq ($(CORTEX_OPAQUE_SHUTTERS),1)
ifneq ($(filter camera-pose-log,$(EDITOR_PLAYTEST_FEATURES)),)
export PSOXIDE_GUEST_OPT ?= size
endif
endif
EDITOR_PLAYTEST_CARGO_FEATURE_FLAGS ?= --features "$(EDITOR_PLAYTEST_FEATURES)"
cook-playtest:
	PSXED_GRID_LOD_FAR=4 PSXED_GRID_LOD_MIN_TILES=2 bin/cook-playtest "$(PROJECT)"

build-editor-playtest:
	sh tools/build_guest_staged.sh --target mipsel-sony-psx -Zjson-target-spec \
	    -Zbuild-std=core,alloc -Zbuild-std-features=compiler-builtins-mem \
	    $(EDITOR_PLAYTEST_CARGO_FEATURE_FLAGS) --features 'aletha-jump stance-exchange background-card-write $(CORTEX_VISIBILITY)'
