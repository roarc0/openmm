# OpenMM

Read [CLAUDE.md](CLAUDE.md) for shared project rules, architecture and the documentation index.

Commit coherent, tested milestones periodically during long tasks. Keep the two project guides aligned as you learn better ways to implement and verify the game. Prefer concise, evidence-based guidance and keep game-specific findings in the feature docs.

When changing a compatibility claim, update [status](docs/status.md) and its [verification record](docs/mm6/checks.md) together. Record durable design choices in [decisions](docs/decisions.md).

Use `scripts/run_og.sh --isolated` for live comparisons. MM6 Quick Start can overwrite `data/new.lod`. Never link the installation into a writable comparison copy.

Keep edition rules, layouts and original constants in their game modules. Share mechanics and infrastructure when callers have the same behavior. Test affected editions when moving shared code.

Classic targets original visuals, timing, input and gameplay. Modern may enhance immersion while preserving gameplay outcomes. Keep their evidence separate. For VI, use [the compatibility map](docs/mm6/coverage.md) and `just mm6-review`. Record code tests, executable findings and paired captures separately. Mark scripted steps, save readbacks and unverified cases explicitly.

Before suggesting VI work, run `just mm6-progress` and check the [delivery ledger](docs/mm6/progress.md). Track concrete gaps under stable case IDs, link a regression or original observation and distinguish missing behavior from missing evidence. Close the specific case when proven. Never infer game completion from a test count. Keep the [VI scorecard](docs/mm6/acceptance.md) scope fixed per version and validate new evidence with `just mm6-progress --log PATH`.

For installed-data runs, set `OPENMM_PATH_MM6` to an absolute installation path and check the files each test needs. A passing test that returned early for missing data provides no evidence. See [the fixture example](openmm-data/src/games/mm6/tables/spells/casting/audit.rs).

Bind fixed gameplay feedback sounds by DSounds name in screen RON. Rust validates the action and reports the outcome. Keep variable sounds driven by the original game tables.
