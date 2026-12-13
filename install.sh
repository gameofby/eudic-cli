#!/bin/sh
# Install the signed-in user's copy of the Eudic release. No credentials needed.
set -eu

if [ "$(uname -s)" != Darwin ] || [ "$(sysctl -n hw.optional.arm64 2>/dev/null)" != 1 ]; then
  echo "This release requires an Apple silicon Mac." >&2
  exit 1
fi

case "${1:-}" in
  --cli-only) plugin=no ;;
  "") plugin=yes ;;
  *) echo "Usage: sh install.sh [--cli-only]" >&2; exit 2 ;;
esac
if [ "$plugin" = yes ]; then
  if ! command -v codex >/dev/null; then
    PATH="$PATH:/Applications/ChatGPT.app/Contents/Resources/codex-cli/CodexCLI.app/Contents/MacOS:/Applications/Codex.app/Contents/Resources"
  fi
  codex plugin add --help >/dev/null || {
    echo "Install or update Codex CLI first, or use --cli-only." >&2
    exit 1
  }
fi

release=https://github.com/gameofby/eudic-cli/releases/latest/download
archive=eudic-macos-arm64.tar.gz
base="$HOME/.local/share/eudic"
mkdir -p "$base" "$HOME/.local/bin"
stage=$(mktemp -d "$base/download.XXXXXXXX")
trap 'rm -rf "$stage"' EXIT
cd "$stage"
curl -fsSL --retry 2 -O "$release/$archive"
curl -fsSL --retry 2 -O "$release/SHA256SUMS"
shasum -a 256 -c SHA256SUMS
mkdir package
tar -xzf "$archive" -C package
executable=plugins/eudic/bin/eudic
test -s package/plugins/eudic/skills/eudic/SKILL.md
test -s package/.agents/plugins/marketplace.json
"package/$executable" --version

destination="$HOME/.local/bin/eudic"
if [ -e "$destination" ] && ! "$destination" --version 2>/dev/null | grep -q '^eudic '; then
  echo "An unrelated executable already exists at $destination." >&2
  exit 1
fi
if [ "$plugin" = yes ]; then
  # Keep a stable marketplace path for Codex across release updates.
  mkdir -p "$base/marketplace"
  ditto package "$base/marketplace"
  codex plugin marketplace add "$base/marketplace"
  codex plugin add eudic@eudic-releases
fi
install -m 755 "package/$executable" "$destination"
"$destination" --version
echo "Installed $destination"
