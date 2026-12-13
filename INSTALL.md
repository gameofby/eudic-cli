# Install Eudic with Codex

On a Mac with an Apple chip, open a local Codex chat and send this message.

> Install Eudic from https://github.com/gameofby/eudic-cli/blob/main/INSTALL.md. Set up the command and skill, then help me sign in privately.

The steps below are for Codex. You only need to sign in to Eudic and paste
your token into the masked window when prompted.

## Instructions for Codex

1. Check that this is a local Apple silicon Mac. Check `codex plugin add --help`.
   If the Codex executable is outside PATH, check the desktop app's bundled
   CLI. If plugin support is unavailable, guide the user through
   [Codex CLI setup](https://developers.openai.com/codex/cli/) before continuing.
2. Download and inspect the [installer](https://raw.githubusercontent.com/gameofby/eudic-cli/main/install.sh).
   Run it with `/bin/sh`. It downloads the latest GitHub release, verifies the
   checksum, installs the executable under `~/.local/bin`, and registers the
   packaged skill and binary with Codex. Use this public download from any directory.

```sh
installer="$(mktemp)" &&
  curl -fsSL https://raw.githubusercontent.com/gameofby/eudic-cli/main/install.sh -o "$installer" &&
  /bin/sh "$installer"
```

3. Run `"$HOME/.local/bin/eudic" --version` and
   `codex plugin list --marketplace eudic-releases --json`. Check that
   `eudic@eudic-releases` is installed and enabled. If the user wants
   Terminal access and their PATH omits `~/.local/bin`, help them add that
   directory to their shell profile.
4. For first use, give the user the [Eudic authorization link](https://my.eudic.net/OpenAPI/Authorization).
   Ask them to sign in and copy the token privately. Run
   `"$HOME/.local/bin/eudic" login` to open the masked Keychain dialog.
   Never inspect the clipboard, token, dialog, or Keychain contents.
   On upgrades, try the existing credential first.
5. Verify access with `"$HOME/.local/bin/eudic" studylists list`. Report
   success without displaying private entries. Start a new Codex chat to load
   the skill. Suggest “Show five words from my default Eudic studylist.”

For help with sign-in, updates, or removal, see the [user guide](docs/getting-started.md).
