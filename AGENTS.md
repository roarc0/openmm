# OpenMM

Read [CLAUDE.md](CLAUDE.md) for shared project rules, architecture and the documentation index.

Commit coherent, tested milestones periodically during long tasks. Keep the two project guides aligned as you learn better ways to implement and verify the game. Prefer concise, evidence-based guidance and keep game-specific findings in the feature docs.

When changing a compatibility claim, update [status](docs/status.md) and its [verification record](docs/mm6/checks.md) together. Record durable design choices in [decisions](docs/decisions.md).

Use `scripts/run_og.sh --isolated` for live comparisons. MM6 Quick Start can overwrite `data/new.lod`. Never link the installation into a writable comparison copy.

Bind fixed gameplay feedback sounds by DSounds name in screen RON. Rust validates the action and reports the outcome. Keep variable sounds driven by the original game tables.
