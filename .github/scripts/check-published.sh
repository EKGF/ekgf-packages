#!/usr/bin/env bash
# Install the wheel from a package index, and check that it is the one that was built.
# Usage: check-published.sh <index-url> <directory with the built wheel>
set -u
index="$1"
wheel=$(find "$2" -name 'ekgf-*.whl')
if [[ ! -f "$wheel" ]]; then
  printf 'Expected exactly one wheel in %s\n' "$2" >&2
  exit 1
fi
name=$(basename "$wheel")
version=${name#ekgf-}
version=${version%%-*}
work=$(mktemp -d) || exit 1
trap 'rm -rf "$work"' EXIT

# A new version can take a moment to appear in the index.
for attempt in 1 2 3 4 5 6; do
  if python3 -m pip download --quiet --no-cache-dir --no-deps --only-binary=:all: \
    --index-url "$index" --dest "$work/download" "ekgf==$version"; then
    break
  fi
  if ((attempt == 6)); then
    printf 'ekgf %s is not available at %s\n' "$version" "$index" >&2
    exit 1
  fi
  sleep 10
done
if ! cmp "$wheel" "$work/download/$name"; then
  printf 'The published wheel differs from the one that was built\n' >&2
  exit 1
fi

python3 -m venv "$work/venv" || exit 1
"$work/venv/bin/python" -m pip install --quiet --no-deps "$work/download/$name" || exit 1
mkdir "$work/program" || exit 1
printf '[tool.ekgf.dependencies]\n"globex/taxonomy-currencies" = "=2026.4.0"\n' \
  >"$work/program/pyproject.toml" || exit 1
output=$("$work/venv/bin/ekgf" check "$work/program") || exit 1
if [[ "$output" != *"globex/taxonomy-currencies =2026.4.0"* ]]; then
  printf 'Unexpected output: %s\n' "$output" >&2
  exit 1
fi
printf 'ekgf %s from %s is the wheel that was built, and it works\n' "$version" "$index"
