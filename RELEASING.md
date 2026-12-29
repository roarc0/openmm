# Release Process

Run the [candidate checks](docs/production.md) first. The Release workflow runs
independently of CI and does not wait for the test suite.

## Creating a release

Use a dedicated release branch based on the reviewed tip of main. You need
a clean checkout, a Git identity and permission to push tags to GitHub via origin.

```bash
just release-check v0.1.0  # Show the commit and tag without writing anything
just release v0.1.0        # Commit the version if needed and push an annotated tag
```

`just release "0.1"` also means `v0.1.0`. Use a version newer than the existing
stable tags on origin. With no arguments, `just release` only builds locally.

The helper refuses to publish from main. It sets the workspace version in
`Cargo.toml` and all three local package versions in `Cargo.lock`. If those
files change, it commits them on the release branch before tagging. Otherwise
it tags the current commit. Only the annotated tag is pushed to origin.
The tagged source archives and Actions builds share the same Cargo version.
Bring the release commit back to main through the usual review process.

Follow the [Release workflow](https://github.com/roarc0/openmm/actions/workflows/release.yml).
All four builds must succeed before the publish job uploads the archives to
[GitHub Releases](https://github.com/roarc0/openmm/releases). If a build fails,
inspect the log and retry the failed job for transient errors. Use a new version
for a corrected commit. If the tag push fails, verify the local tag and remote
state before retrying the push shown by the helper.

## Rehearsing the builds

Run the Release workflow manually from GitHub Actions to build all four archives
without publishing. Pull requests changing the workflow or release helpers also
run this rehearsal. These downloads use a temporary version of `0.0.0`.

Each job extracts its archive outside the checkout, checks every packaged file
against its source and runs `openmm --help`. Linux also runs that command on a
clean Ubuntu 26.04 image with runtime libraries. Windows uses a restricted PATH
on the hosted runner. macOS 26 verifies an ad-hoc signature on each architecture.
These checks do not exercise graphics, audio or gameplay. The macOS downloads
lack Developer ID signing and notarization. Windows builds are unsigned.

## Release Artifacts

Each release includes `SHA256SUMS` and the following archives. Compare the
download digest with its entry using `sha256sum FILE` on Linux,
`shasum -a 256 FILE` on macOS or `Get-FileHash FILE` in PowerShell.

- `openmm-linux-x86_64.tar.gz` - Linux binary
- `openmm-windows-x86_64.zip` - Windows binary
- `openmm-macos-x86_64.tar.gz` - macOS Intel binary
- `openmm-macos-aarch64.tar.gz` - macOS Apple Silicon binary

> [!NOTE]
> Each archive also includes `LICENSE`, `NOTICE` and the `assets/` directory copied from `openmm/assets/`, which contains required engine metadata and configuration.

### Game Data (end-user setup)

The binaries do not include MM6 game data. End users must supply their own copy. The engine searches for data in this order:

1. **`OPENMM_PATH_MM6` environment variable** — set it to the MM6 installation directory (the one containing the `data/` subfolder with `.lod` files).
2. **`mm6/` folder next to the binary** — place your MM6 installation as `mm6/` in the same directory as the executable, with the original `mm6/data/`, `mm6/Sounds/` and `mm6/Anims/` directories intact. This is the recommended layout for release builds.
3. **`data/mm6/` folder** — fallback path used primarily for development in the source repository (`data/mm6/data/`).

See the [player guide](docs/playing.md#use-an-existing-installation) for a full example.

## Versioning

We follow [Semantic Versioning](https://semver.org/):
- `MAJOR.MINOR.PATCH` (e.g., `1.0.0`)
- Increment MAJOR for breaking changes
- Increment MINOR for new features
- Increment PATCH for bug fixes

Since we're pre-1.0, use `0.MINOR.PATCH` format.
