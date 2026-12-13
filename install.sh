#!/bin/sh
# Install the latest GitHub release of the eudic command on Apple silicon macOS.
set -eu

if [ "$(uname -s)" != Darwin ] ||
  [ "$(uname -m)" != arm64 ]; then
  echo "This installer requires an Apple silicon Mac." >&2
  exit 1
fi

install_dir="${EUDIC_INSTALL_DIR:-$HOME/.local/bin}"
case "$install_dir" in
  /*) ;;
  *)
    echo "EUDIC_INSTALL_DIR must be an absolute path." >&2
    exit 1
    ;;
esac

release=https://github.com/gameofby/eudic-cli/releases/latest/download
archive=eudic-macos-arm64.tar.gz
stage=$(mktemp -d "${TMPDIR:-/tmp}/eudic-install.XXXXXXXX")
trap 'rm -rf "$stage"' EXIT HUP INT TERM

curl -fsSL --retry 2 "$release/$archive" -o "$stage/$archive"
curl -fsSL --retry 2 "$release/SHA256SUMS" -o "$stage/SHA256SUMS"
(
  cd "$stage"
  shasum -a 256 -c SHA256SUMS
)
tar -xzf "$stage/$archive" -C "$stage"
test -x "$stage/eudic"
"$stage/eudic" --version >/dev/null

mkdir -p "$install_dir"
destination="$install_dir/eudic"
if [ -e "$destination" ] &&
  ! "$destination" --version 2>/dev/null | grep -q '^eudic '; then
  echo "An unrelated executable already exists at $destination." >&2
  exit 1
fi

install -m 755 "$stage/eudic" "$destination"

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

"$destination" --version
echo "Installed $destination"
echo "Open a new Terminal window, then run: eudic help"
