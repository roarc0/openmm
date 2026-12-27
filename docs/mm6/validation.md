# Comparing a player action with MM6.exe

[Investigation queue](investigations.md) · [Executable identity](evidence.md) · [Matched run template](checks.md#matched-run-template) · [Save investigations](save-runs.md)

## Choose one question

Write an observable prediction before editing. For example, “After G9, will clicking the same topic again after restart change any character’s XP?” Record a control that should produce a different outcome. After a mismatch, reduce the steps to the first changed field or frame.

| Evidence | What it answers | What to keep |
| --- | --- | --- |
| Table, script or code inspection | Where a value originates and which branch might run | Edition hash, asset member, event and original step, or VA versus file offset |
| Isolated regression | Whether this revision obeys a rule on specified inputs | Fully qualified test, controlled draws, fixture and failing assertion before the fix |
| Headless scenario | Whether systems cooperate under the supplied setup | List every direct event, injected item, teleport, fast-forward and disabled enemy |
| Native re-save | Whether the other engine can load and preserve an exported state | Digests of source and output, changed fields, omitted fields and next action after load |
| Independent play | Whether the same inputs and prerequisites produce the same outcome | Two input records, before and after saves, measured time and visible feedback |

## Prepare

Run from the repository root in Bash. Substitute the absolute root of the owned installation if it lives elsewhere. `just dev-check` runs the Python tools and ledger checks on Linux with Pillow, without running Cargo or loading a game.

```bash
export OPENMM_PATH_MM6="$PWD/data/mm6"
git rev-parse HEAD
git status --short
just mm6-progress --gaps
just dev-check
just mm6-preflight --campaign
```

Preflight checks for nonempty MM6.exe, the new-game template and the four core LODs. Campaign mode also looks for a video archive. Compare the printed executable digest with [the baseline](evidence.md) and retain the template digest. A different digest needs its own observation. A matching executable cannot identify a modified archive. File presence cannot guarantee valid tables, specific movies, sounds or individual test execution. Check extra fixtures required by the test.

`just gameplay` resolves the installation before building and passes an absolute root to the test process. Use the root containing `MM6.exe` and `data/` for all commands. `just gameplay campaign` and `all` include movie playback. Use `just gameplay goblinwatch`, `combat`, `town` or `world` for focused checks. Add `--report target/CASE.json` with a fresh name outside the installation. Gameplay reports, route exports and live runs reject destinations inside the installation before launching Cargo. The runner resolves each exact test name and clears inherited Goblinwatch worker and checkpoint export settings. Use `just route-diff export` to write checkpoints explicitly. A passing test that returned early still needs investigation.

## Collect the smallest useful evidence

- **One pair of saves.** Run `just mm6-save-diff ORIGINAL.mm6 OPENMM.mm6 --strict`. Output is JSON with field paths and both values. Exit 0 means no reported difference in strict mode, 1 means differences and 2 means invalid input. Omit strict mode for exploratory reports. Use the [field limits](save-runs.md#what-the-probe-can-see).
- **Manual play.** Launch `scripts/run_og.sh --isolated` for the original. Use disposable copies, including for any saves you move between engines. Confirm the active installation and save directory. Never point a writable copy at original files through links. Use a separate Classic client and save location. Record the visible state before pressing the next key.
- **Automated opening route.** On a [configured Linux capture host](checks.md#paired-route-comparison), choose a new output directory outside the installation. These runs contain private material.

```bash
run=target/vi-temple-01
just route-diff live "$run" --temple
just mm6-review "$run" --out "$run/regions"
just route-diff compare "$run/original" "$run/openmm" "$run/recheck" --temple --require-frames
```

The live command exports OpenMM checkpoints, starts an independent original Quick Start and re-saves later checkpoints in MM6. Read `diff/report.json` for state and encounter evidence. Offline comparison of the same files remains readback. For independent play collect the [named stops](../../scripts/route_diff.py) separately in each engine. Omit `--temple` for the six-stop route. Use `just route-diff export NEW_DIRECTORY` for OpenMM saves alone.

## Diagnose and hand off

1. Recheck initial map, pose, clock, party, enemies and control mode. If an initial field differs, compare the preceding checkpoint first.
2. Repeat each engine on its own. For random outcomes retain each denominator, roll source if observable and outcome. Separate reproducible ordering errors from variation. Avoid tuning from one sample.
3. Reproduce the smallest failure in the appropriate crate. Rerun the same input after the change, then its negative control, restart and adjacent scenario. Keep any earlier failing evidence.
4. Fill the [matched run template](checks.md#matched-run-template). Report the first difference, its player consequence, commands actually run, unresolved evidence and the next discriminating input. Link the exact case in [progress](progress.md). Use [the complete log procedure](acceptance.md#baseline-and-next-run) for scorecard evidence. Use the full Cargo log. An unfinished test suite invalidates the run even if an earlier suite passed. Never publish local saves, screenshots, dumps or machine paths.
