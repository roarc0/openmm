# Production readiness review

[Player acceptance](mm6/playability.md) · [Investigation queue](mm6/investigations.md) · [Release procedure](../RELEASING.md) · [Backlog](todo.md)

This is a proposed review for a VI release candidate. Keep a preview release clearly scoped to the routes that have evidence. A public claim of a complete campaign needs the actual start-to-credits run. VII and VIII need their own evidence.

## What the repository currently enforces

Recheck the workflow files before acting.

| Inspect | Finding | Failure that can escape |
| --- | --- | --- |
| [Development checks](../.github/workflows/development.yml) | Pull requests run the Git index guard, Python tests and VI ledger checks on Linux. | A clean index cannot certify the release archive or identify every copied asset. Inspect the final package separately. |
| [CI](../.github/workflows/ci.yml) | Manual dispatch runs lint, tests and workspace builds. Version tags check all workspace targets while Release builds the game. | A change can compile and still regress loading, rules or scripts. A green build does not establish a test run. |
| [Coverage](../.github/workflows/coverage.yml) | A separate workflow invokes workspace coverage. | A data-dependent test can return early. A coverage upload cannot identify which player actions ran. |
| [Publication](../.github/workflows/release.yml) | A single publish job waits for all four locked builds, extracted file comparisons and CLI launch checks. The Apple silicon build is cross-compiled on an Intel runner because arm64 runners were often unavailable. Only its signature and architecture are checked. | A successful help command cannot verify graphics, audio or gameplay. An Apple silicon binary that fails to start would not be caught. |
| [Features](../openmm/Cargo.toml) and [recipes](../justfile) | The dev feature enables Bevy dynamic linking. Native optimization targets the build CPU. Regular release builds use neither shortcut. | Testing only a developer executable can miss a dependency on the build tree. |
| [Release helper](../scripts/release.sh) | Tags HEAD and pushes only the tag. | Any clean branch can be published. Rehearse with `just release-check v0.1.0` and inspect the commit. |

## Proposed checks in order

1. **Before merging.** Confirm the data-free development job passed on the candidate revision. Run formatting, Clippy and locked Rust tests on a clean checkout. Investigate any failed jobs before tagging. Test parser fixtures without private assets. Record which installed tests are excluded. Build the actual target matrix.
2. **Before selecting a candidate.** Record revision, clean status, toolchain, lockfile, enabled features and target. Use [the fixture procedure](mm6/validation.md) privately. Run the installed suite and scorecard log check at that revision. Track flaky, skipped and staged tests separately. Reproduce any crash or save loss before proceeding.
3. **Before distribution.** Build once per target, collect unpublished artifacts and inspect those exact bytes. Create a manifest with target, version, revision, archive digest and content listing. Verify that every advertised platform passed before publication. Test a deliberate failing target in a dry run.
4. **Before claiming campaign support.** Attach [the continuous route evidence](mm6/campaign-runs.md) and [save recovery checks](mm6/save-runs.md). Record the last reachable objective if the route stops. List optional content gaps, support limits and deliberate deviations separately.
5. **After an authorized release.** Compare downloaded digests with the approved candidate manifest. Repeat clean start and checkpoint reload. Preserve the previous build and a compatible backup. If new saves cannot load in the earlier version, document that before recommending rollback.

## Clean archive trial

Use fresh temporary directories and a disposable user profile. Keep the installation read-only. Test the Linux tarball, Windows ZIP and both macOS architectures on matching hosts. Keep unsupported targets explicitly untested.

| Trial | Pass condition |
| --- | --- |
| Archive inventory | Correct executable and runtime assets. Check edition menus and shared shaders. Review license and notice inclusion. Reject unexpected saves, archives, logs, local configs and absolute private paths. |
| Launch with no installation | Clear recovery path. No crash, fabricated progress or writes into an installation. |
| Launch with a valid installation | Start outside the checkout with no development asset or library paths. Select an installation with spaces in its name. Reach the menu, skip intro, check audio and open a world. Repeat from another working directory. |
| Persistence | Create a custom party and named checkpoint. Quit, restart, load, cancel an overwrite and verify the source digest. Load a disposable earlier-version checkpoint and compare the next action. |
| Degraded environment | Missing optional media, unavailable audio output, read-only save destination and corrupt test slot produce recoverable behavior. Retain the last good slot. |
| Sustained play | Complete the advertised route, repeat travel, enter combat, use a spell, play a movie and return to menu. Record [frame timing and resource growth](mm6/presentation-runs.md#frame-time-and-reliability). |

## Candidate report

Record one row per target with the build identity, archive digest, hardware, tested installation fingerprint, first launch result, last completed route, reload result, blockers and next action. Treat data loss, startup failure on an advertised target and mandatory progression stops as release blockers for that scope. Give cosmetic deviations a reproducible case and explicit disposition. Never use a combined completion percentage for the decision.
