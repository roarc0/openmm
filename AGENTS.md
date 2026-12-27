# OpenMM

Use this workflow for all agents. Read [implementation rules](CLAUDE.md#rules), [architecture](CLAUDE.md#architecture) and the [documentation index](CLAUDE.md#documentation-index) for the code you touch.

## Choose work

Start with [the VI task guide](docs/mm6/README.md#pick-the-next-task) for a player-facing issue or [engineering tasks](docs/todo.md#engine-structure) for maintenance. Prefer the smallest change that removes a reproduced failure or demonstrated duplication. Keep broader refactors separate.

Commit coherent, tested milestones periodically during long tasks. Keep the two project guides aligned as you learn better ways to implement and verify the game. Prefer concise, evidence-based guidance and keep game-specific findings in the feature docs.

When changing a compatibility claim, update [status](docs/status.md) and its [verification record](docs/mm6/checks.md) together. Record durable design choices in [decisions](docs/decisions.md).

## Investigate safely

Use `scripts/run_og.sh --isolated` for live comparisons. MM6 Quick Start can overwrite `data/new.lod`. Never link the installation into a writable comparison copy.

Keep edition rules, layouts and original constants in their game modules. Share mechanics and infrastructure when callers have the same behavior. Test affected editions when moving shared code.

Classic targets original visuals, timing, input and gameplay. Modern may enhance immersion while preserving gameplay outcomes. Keep their evidence separate. For VI, use [the compatibility map](docs/mm6/coverage.md) and `just mm6-review ROOT --out NEW_DIRECTORY`. Record code tests, executable findings and paired captures separately. Mark scripted steps, save readbacks and unverified cases explicitly.

Before suggesting VI work, run `just mm6-progress` and check the [delivery ledger](docs/mm6/progress.md). Track concrete gaps under stable case IDs, link a regression or original observation and distinguish missing behavior from missing evidence. Close the specific case when proven. Never infer game completion from a test count. Keep the [VI scorecard](docs/mm6/acceptance.md) scope fixed per version and validate new evidence with `just mm6-progress --log PATH`.

Choose one [investigation](docs/mm6/investigations.md) and state the player action, expected change and negative control. Check the current revision and open edits. Start with the first divergent input, tick or saved field. Preserve a minimal failing regression before changing a rule.

For installed runs, set `OPENMM_PATH_MM6` to the absolute installation root. Run `just mm6-preflight` (add `--campaign` for movies) and verify test-specific fixtures. Early returns provide no evidence. Follow the [comparison procedure](docs/mm6/validation.md). Use `just mm6-save-diff ORIGINAL OPENMM` for selected party fields.

## Verify and hand off

Run `just dev-check` after changing investigation tools or ledgers. Report the case ID, revision, commands run, staged steps, first mismatch and remaining uncertainty. Keep private captures and saves outside Git. Recheck overlapping edits before committing.

Bind fixed gameplay feedback sounds by DSounds name in screen RON. Rust validates the action and reports the outcome. Keep variable sounds driven by the original game tables.
