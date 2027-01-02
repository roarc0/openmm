# OpenMM agent guide

OpenMM runs Might and Magic VI, VII and VIII from the player's installation.
VI is the active target. Preserve gameplay across Classic and Modern presentation.
Edit this file directly. `CLAUDE.md` is a relative symlink.

## Hard rules

- Work on a dedicated branch. Never commit or push directly to `main`.
- Create worktrees under `../openmm_dev/worktrees/` relative to the main checkout. Once a branch is done, preserve local data and remove its clean worktree with `git worktree remove`.
- Share the main checkout's build cache. Right after `git worktree add`, run
  `ln -s "$(git rev-parse --path-format=absolute --git-common-dir)/../target" target` in the
  worktree, before any cargo or `just` command.
  The link is ignored by `/target`. Never let a worktree build its own `target/`.
  `git worktree remove` deletes only the link.
- When you find a faster way to build, test or iterate, record it in this file.
- When switching worktrees, Cargo can reuse a test binary or library from the
  previous checkout. If a new test is missing or Cargo reports a missing method
  that exists, touch one changed source in each affected crate and rerun the
  focused tests. This keeps the shared Bevy build intact.
- After VI preflight, run default and installed regressions in one build with
  `cargo test -p openmm --lib -- --include-ignored <default_filter> <installed_filter>`.
  Check the output for both names before relying on the result.
- To retry a test filter without waiting for Cargo’s build lock, run the binary
  from the last successful `Running unittests` line with `--list` first. Only
  reuse it if the source and binary are unchanged and it lists your new tests.
- Never commit, attach or ship original files, extracts, saves, captures, dumps or disassembly.
  Keep personal paths and private material out of logs, fixtures and CI artifacts.
- Treat installations and original saves as read-only. Compare on disposable copies.
  Use `scripts/run_og.sh --isolated` for live runs. Quick Start can overwrite `data/new.lod`.
- Load game content from the installation. Never transcribe dialogue or tables into source.
  Implement observed behavior independently. Record the edition and evidence for each rule.
- Keep default tests independent of game data. Generate synthetic fixtures.
  Explicitly selected installed tests must fail if required inputs are missing.

## Gameplay state changes

- Before adding a way to change gameplay state, find the existing writers. Give the
  system that owns the state one operation for each shared action. Callers should
  express intent, such as applying a condition to a party member with a known cause.
  Reuse or extend that operation instead of writing fields and repeating its steps.
- Keep validation, timestamps, derived stats and save synchronization together in
  the owning code. Return or emit the outcome once. Let presentation use the cause
  and outcome to select portrait changes, animation, voice and sound, including
  intentional silence. Loading a save restores state without replaying the action.
- Test through different callers. Check both the resulting state and the feedback,
  including blocked or repeated attempts. Record remaining bypasses in the
  [engineering backlog](docs/todo.md#engine-structure).

## Work on one case

1. Check the branch, revision and open edits. Agree on file ownership when working in parallel.
2. Pick a [VI investigation](docs/mm6/investigations.md) or [maintenance task](docs/todo.md).
   For VI, run `just mm6-progress --gaps` and use the existing case ID.
3. State the expected outcome and a negative control. Reproduce a bug with a failing test.
   If sources disagree, record the uncertainty and the next observation that would resolve it.
4. Make the smallest coherent change. Keep archive access in `openmm-archive`, formats and
   pure rules in `openmm-data`, gameplay and presentation in `openmm`. Test affected editions.
5. Verify the observable result. Separate scripted setup, executable observations and live play.
   Close only the proven scope using the [case workflow](docs/README.md#one-change-from-discovery-to-merge).

## Before a PR

- Check lighting or texture changes visually with `OPENMM_LIGHTING_SWEEP` (see the
  [engine reference](docs/engine.md#build)) instead of manual play.
- Run focused tests. For Rust run `just test` and `just lint`. For VI installations set
  `OPENMM_PATH_MM6` and run `just mm6-preflight` before selecting installed tests.
- If concurrent worktrees keep reusing the wrong test binary, give the affected
  crate a distinct test profile setting for that run, e.g.
  `cargo test -p openmm --lib --config 'profile.test.package.openmm.codegen-units=128' FILTER`.
  This reuses Bevy. Check that the named test ran.
- Update the affected docs and [index](docs/README.md#documentation-index). Run `just dev-check`
  on Linux with Pillow. See the [engine reference](docs/engine.md) for build and debugging commands.
- Remove abandoned experiments. Stage only your changes, run `just repo-check` and review
  `git diff --cached`. Inspect assets manually for copied material.
- Commit tested changes with `git commit --no-gpg-sign`. Compare the branch with the current
  base after conflict resolution. Report overlap, checks run, skips and remaining gaps.
