#!/usr/bin/env bash
set -eu
# Parallelize independent CPU suites on the same runner. Vulkan and
# frontend process tests keep the workflow's single test thread.
case "${1##*/}" in
  cold_runs-*|spu_batches-*|psxed_project-*|psxed_ui-*) export RUST_TEST_THREADS=2 ;;
esac
exec "$@"
