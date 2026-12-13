#!/bin/sh
# Install the latest eudic release and its Codex plugin on Apple silicon macOS.
set -eu

if [ "$(uname -s)" != Darwin ] ||
  [ "$(uname -m)" != arm64 ]; then
  echo "This installer requires an Apple silicon Mac." >&2
  exit 1
fi

case "${1:-}" in
  "") install_plugin=yes ;;
  --cli-only) install_plugin=no ;;
  *)
    echo "Usage: install.sh [--cli-only]" >&2
    exit 2
    ;;
esac

if [ "$install_plugin" = yes ]; then
  if ! command -v codex >/dev/null 2>&1; then
    PATH="$PATH:/Applications/ChatGPT.app/Contents/Resources/codex-cli/CodexCLI.app/Contents/MacOS:/Applications/Codex.app/Contents/Resources"
    export PATH
  fi
  if ! command -v codex >/dev/null 2>&1 ||
    ! codex plugin --help >/dev/null 2>&1; then
    echo "Install or update Codex first, or run with --cli-only." >&2
    exit 1
  fi
fi

install_dir="${EUDIC_INSTALL_DIR:-$HOME/.local/bin}"
case "$install_dir" in
  /*) ;;
  *)
    echo "EUDIC_INSTALL_DIR must be an absolute path." >&2
    exit 1
    ;;
esac

release="${EUDIC_RELEASE_BASE_URL:-https://github.com/gameofby/eudic-cli/releases/latest/download}"
archive=eudic-macos-arm64.tar.gz
stage=$(mktemp -d "${TMPDIR:-/tmp}/eudic-install.XXXXXXXX")
trap 'rm -rf "$stage"' EXIT HUP INT TERM

curl -fsSL --retry 2 "$release/$archive" -o "$stage/$archive"
curl -fsSL --retry 2 "$release/SHA256SUMS" -o "$stage/SHA256SUMS"
(
  cd "$stage"
  shasum -a 256 -c SHA256SUMS
)
mkdir "$stage/package"
tar -xzf "$stage/$archive" -C "$stage/package"
executable="$stage/package/plugins/eudic/bin/eudic"
test -x "$executable"
test -s "$stage/package/plugins/eudic/skills/eudic/SKILL.md"
test -s "$stage/package/plugins/eudic/.codex-plugin/plugin.json"
test -s "$stage/package/.agents/plugins/marketplace.json"
"$executable" --version >/dev/null

mkdir -p "$install_dir"
destination="$install_dir/eudic"
if [ -e "$destination" ] &&
  ! "$destination" --version 2>/dev/null | grep -q '^eudic '; then
  echo "An unrelated executable already exists at $destination." >&2
  exit 1
fi
install -m 755 "$executable" "$destination"

if [ "$install_dir" = "$HOME/.local/bin" ]; then
  profile="${ZDOTDIR:-$HOME}/.zshrc"
  marker="# Added by the Eudic CLI installer"
  if ! grep -F "$marker" "$profile" >/dev/null 2>&1; then
    {
      printf '\n%s\n' "$marker"
      printf '%s\n' \
        'case ":$PATH:" in *":$HOME/.local/bin:"*) ;; *) export PATH="$HOME/.local/bin:$PATH" ;; esac'
    } >>"$profile"
  fi
fi

if [ "$install_plugin" = yes ]; then
  marketplace="$HOME/.local/share/eudic/marketplace"
  rm -rf "$marketplace"
  mkdir -p "$(dirname "$marketplace")"
  ditto "$stage/package" "$marketplace"

  marketplaces="$stage/marketplaces.json"
  if ! codex plugin marketplace list --json >"$marketplaces" 2>/dev/null ||
    ! grep -F "\"$marketplace\"" "$marketplaces" >/dev/null; then
    codex plugin marketplace add "$marketplace"
  fi

  codex plugin remove eudic@eudic-releases >/dev/null 2>&1 || true
  codex plugin add eudic@eudic-releases
fi

"$destination" --version
echo "Installed $destination"
if [ "$install_plugin" = yes ]; then
  echo "Installed the eudic Codex plugin."
fi
echo "Open a new Terminal window, then run: eudic help"
