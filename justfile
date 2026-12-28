set positional-arguments

# Preserve the map= and save= shortcuts and pass other arguments directly to OpenMM.
launch := '''
    case "${1-}" in
      map=*)  target=${1#map=};  shift; set -- --map "$target" --skip-intro true "$@" ;;
      save=*) target=${1#save=}; shift; set -- --save "$target" --skip-intro true "$@" ;;
    esac;
    '''

# Build the development executable
build:
    cargo build -p openmm --features openmm/dev

# Build locally without arguments, or push a release tag (e.g. just release v0.1.0)
release version="":
    if [ -n "$1" ]; then ./scripts/release.sh "$1"; else cargo build --locked --release -p openmm; fi

# Check the version and show the commit without tagging or pushing
release-check version:
    ./scripts/release.sh --dry-run "$1"

# Optimize for this CPU only
release-native:
    RUSTFLAGS="-C target-cpu=native ${RUSTFLAGS:-}" cargo build --locked --release -p openmm

# Run the game, optionally with map=oute3, save=autosave, or CLI flags
run *args:
    {{ launch }} cargo run -p openmm --features openmm/dev -- "$@"

alias editor := run-editor

run-editor *args:
    cargo run -p openmm --features openmm/dev,openmm/editor -- --editor --skip-intro true "$@"

run-release *args:
    {{ launch }} cargo run --release -p openmm -- "$@"

run-release-native *args:
    {{ launch }} RUSTFLAGS="-C target-cpu=native ${RUSTFLAGS:-}" cargo run --release -p openmm -- "$@"

# Run the original game with Proton 11.0, or pass --choose for a menu of builds
run-og *args:
    ./scripts/run_og.sh "$@"

# Log system timings every two seconds
profile *args:
    {{ launch }} cargo run -p openmm --features openmm/dev,openmm/perf_log -- "$@"

profile-chrome-dev *args:
    {{ launch }} cargo run -p openmm --features openmm/dev,bevy/trace_chrome -- "$@"

# Open the resulting trace in Perfetto
profile-chrome *args:
    {{ launch }} cargo run --profile profiling -p openmm --features bevy/trace_chrome -- "$@"

# Start the Tracy profiler before running
profile-tracy *args:
    {{ launch }} cargo run --profile profiling -p openmm --features bevy/trace_tracy -- "$@"

check:
    cargo check --workspace

clippy:
    cargo clippy --workspace -- -W clippy::all

fix:
    cargo clippy --fix --allow-dirty --workspace -- -W clippy::all
    cargo fmt --all
    cargo clippy --workspace -- -W clippy::all

fmt:
    cargo fmt --all

fmt-check:
    cargo fmt --all -- --check

test:
    cargo test --workspace

lint: fmt-check clippy

# Run the installed combat tests with systems in a random but repeatable order
test-shuffled seed="1":
    OPENMM_SHUFFLE_SEED="$1" cargo test -p openmm --lib --features shuffle -- --include-ignored encounter_tests shuffle::

test-ci:
    bash scripts/test_ci.sh

# Extract original LODs and index the outdoor maps of one or all installations
extract game="all" output="data/dump":
    cargo run -p openmm-data --bin extract_game -- "$1" "$2"

dump: dump_assets dump_sounds dump_saves dump_vid

dump_assets:
    cargo run --release -p openmm-data --bin dump_assets

dump_sounds:
    cargo run --release -p openmm-data --bin dump_sounds

dump_saves:
    cargo run --release -p openmm-data --bin dump_saves

dump_vid:
    cargo run --release -p openmm-data --bin dump_vid

alias patch-sounds := patch_sounds

patch_sounds:
    cargo run --release -p openmm-data --bin patch_snd

clean:
    cargo clean

check-data:
    cargo run --release -p openmm-data --example data_roundtrip

help:
    @just --list

# Headless installed-data regressions. Optional route: campaign, goblinwatch, world, combat, town.
gameplay *args:
    python3 -B scripts/gameplay.py "$@"

# Compare the opening route. Add --temple for the Abandoned Temple detour.
route-diff *args:
    python3 -B scripts/route_diff.py "$@"

# Compare two frames or visible windows in MM6 coordinates (requires Pillow).
visual *args:
    python3 scripts/visual.py "$@"

# Compare matching Classic screenshots by region in a local HTML report.
mm6-review *args:
    python3 -B scripts/mm6_review.py "$@"

# Summarize VI evidence and optionally cross-check a Cargo test log.
mm6-progress *args:
    python3 -B scripts/mm6_progress.py "$@"

# Check VI reaction call sites and compare optional paired gameplay logs.
mm6-reactions *args:
    python3 -B scripts/mm6_reactions.py "$@"

# Check installed VI inputs and print executable and template fingerprints.
mm6-preflight *args:
    python3 -B scripts/mm6_fixtures.py "$@"

# Inspect staged and tracked files, including forced additions.
repo-check:
    python3 -B scripts/repo_guard.py

# Test local development tools without installed game data (Linux, Pillow).
dev-check: repo-check
    python3 -B -m unittest discover -s scripts
    python3 -B scripts/mm6_progress.py

# Compare two native saves without requiring a complete route or installed game.
mm6-save-diff *args:
    python3 -B scripts/route_state.py "$@"

# Compare the installed VI inventory with one or more local resource traces.
mm6-resources +traces:
    #!/usr/bin/env bash
    set -euo pipefail
    export LC_ALL=C
    dir=target/mm6-resources
    mkdir -p "$dir"
    unset OPENMM_RESOURCE_TRACE
    cargo run -q -p openmm-data --example resource_audit -- "$@" > "$dir/inventory.tsv"
    cargo run -q -p openmm-data --example resource_audit -- --loot > "$dir/loot.tsv"
    awk -F '\t' 'NR==1 || ($5=="unseen" && $9!="")' "$dir/inventory.tsv" > "$dir/unseen-loot.tsv"
    awk -F '\t' 'NR>1 && ($5=="read" || $5=="unseen") {print $1 FS $2 FS $4 FS $3}' "$dir/inventory.tsv" | sort | uniq > "$dir/all.tsv"
    awk -F '\t' '$5=="read" {print $1 FS $2 FS $4 FS $3}' "$dir/inventory.tsv" | sort | uniq > "$dir/used.tsv"
    awk -F '\t' 'NR==1 || ($5!="debug" && $5!="template" && $7!="" && ($8=="" || $5=="unseen"))' "$dir/inventory.tsv" > "$dir/event-gaps.tsv"
    awk -F '\t' '$1=="dispatch" {print $2}' "$@" | sort | uniq > "$dir/dispatches.txt"
    cd "$dir"
    comm -23 all.tsv used.tsv > unseen.tsv
    diff -u all.tsv used.tsv > resources.diff || test "$?" -eq 1
    wc -l all.tsv used.tsv unseen.tsv
