#!/usr/bin/env bash
# Publish only the annotated tag. GitHub Actions builds the tagged commit.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."

fail() { echo "Release: $*" >&2; exit 1; }

dry_run=false
if [[ ${1:-} == --dry-run ]]; then
    dry_run=true
    shift
fi
number='(0|[1-9][0-9]*)'
[[ $# == 1 && $1 =~ ^v?$number\.$number(\.$number)?$ ]] ||
    fail "expected MAJOR.MINOR or MAJOR.MINOR.PATCH (optional v prefix)"
version=${1#v}
[[ $version == *.*.* ]] || version+=.0
tag=v$version

status=$(git status --porcelain)
[[ -z $status ]] || fail "commit or stash local changes first"
base=$(git rev-parse HEAD)
refs=$(git ls-remote --refs origin 'refs/tags/v*')
latest=$(awk '$2 ~ /^refs\/tags\/v[0-9]+\.[0-9]+\.[0-9]+$/ {sub(/^refs\/tags\/v/, "", $2); print $2}' <<< "$refs" | sort -V | tail -1)
if [[ -n $latest ]]; then
    [[ $version != "$latest" && $(printf '%s\n' "$version" "$latest" | sort -V | tail -1) == "$version" ]] ||
        fail "$version must be newer than $latest"
fi
if git show-ref --verify --quiet "refs/tags/$tag"; then
    fail "local tag $tag already exists"
fi

if $dry_run; then
    echo "Would set Cargo to $version on $base, commit any version change, and push only $tag to origin."
    exit 0
fi
if [[ $(git branch --show-current) == main ]]; then
    fail "use a dedicated release branch so the version commit stays off main"
fi
python3 scripts/release_version.py "$tag"
if ! git diff --quiet -- Cargo.toml Cargo.lock; then
    git commit --no-gpg-sign -m "Set Cargo workspace version to $version" -- Cargo.toml Cargo.lock
    base=$(git rev-parse HEAD)
fi
git tag -a "$tag" "$base" -m "Release $tag"
git push --no-follow-tags origin "refs/tags/$tag" ||
    fail "local tag retained. Check origin before retrying git push --no-follow-tags origin refs/tags/$tag"
echo "Pushed $tag at $base. Follow the Release workflow on GitHub."
