#!/bin/sh
# Package the CLI and Codex plugin for an Apple silicon macOS release.
set -eu

if [ "$#" -ne 3 ]; then
  echo "Usage: scripts/package-release.sh TARGET VERSION OUTPUT_DIR" >&2
  exit 2
fi

target=$1
version=$2
output_dir=$3
root=$(CDPATH= cd -- "$(dirname "$0")/.." && pwd)
binary="${EUDIC_BINARY:-$root/target/$target/release/eudic}"
archive=eudic-macos-arm64.tar.gz
mkdir -p "$output_dir"
output_dir=$(CDPATH= cd -- "$output_dir" && pwd)

test -x "$binary"
test "$("$binary" --version)" = "eudic $version"
test "$(plutil -extract version raw -o - \
  "$root/plugins/eudic/.codex-plugin/plugin.json")" = "$version"
plutil -convert json -o /dev/null \
  "$root/.agents/plugins/marketplace.json"
plutil -convert json -o /dev/null \
  "$root/plugins/eudic/.codex-plugin/plugin.json"

stage=$(mktemp -d "${TMPDIR:-/tmp}/eudic-package.XXXXXXXX")
trap 'rm -rf "$stage"' EXIT HUP INT TERM

mkdir -p \
  "$stage/.agents/plugins" \
  "$stage/plugins/eudic/.codex-plugin" \
  "$stage/plugins/eudic/bin" \
  "$stage/plugins/eudic/skills/eudic"
cp "$root/.agents/plugins/marketplace.json" "$stage/.agents/plugins/"
cp "$root/plugins/eudic/.codex-plugin/plugin.json" \
  "$stage/plugins/eudic/.codex-plugin/"
cp "$root/plugins/eudic/skills/eudic/SKILL.md" \
  "$stage/plugins/eudic/skills/eudic/"
install -m 755 "$binary" "$stage/plugins/eudic/bin/eudic"

(
  cd "$stage"
  COPYFILE_DISABLE=1 tar -czf "$output_dir/$archive" \
    .agents \
    plugins
)
(
  cd "$output_dir"
  shasum -a 256 "$archive" >SHA256SUMS
)

check=$(mktemp -d "${TMPDIR:-/tmp}/eudic-check.XXXXXXXX")
trap 'rm -rf "$stage" "$check"' EXIT HUP INT TERM
tar -xzf "$output_dir/$archive" -C "$check"
test "$("$check/plugins/eudic/bin/eudic" --version)" = "eudic $version"
test -s "$check/plugins/eudic/skills/eudic/SKILL.md"
plutil -convert json -o /dev/null \
  "$check/.agents/plugins/marketplace.json"
plutil -convert json -o /dev/null \
  "$check/plugins/eudic/.codex-plugin/plugin.json"

echo "Created $output_dir/$archive"
