# Install Eudic with Codex

On a Mac with an Apple chip, open a local Codex chat and send this message.

> Install Eudic from https://github.com/gameofby/eudic-cli/blob/main/INSTALL.md. Run eudic help, then help me sign in privately.

The steps below are for Codex. You only need to sign in to Eudic and paste
your token into the masked window when prompted.

## Instructions for Codex

1. Check that this is a local Apple silicon Mac. The standalone CLI includes
   the instructions for agents in `eudic help`.
2. Download and inspect the [installer](https://raw.githubusercontent.com/gameofby/eudic-cli/main/install.sh).
   Use `--cli-only` to install the verified executable under `~/.local/bin`.

```sh
installer="$(mktemp)" &&
  curl -fsSL https://raw.githubusercontent.com/gameofby/eudic-cli/main/install.sh -o "$installer" &&
  /bin/sh "$installer" --cli-only
```

3. Run `"$HOME/.local/bin/eudic" --version` and `"$HOME/.local/bin/eudic" help`.
   Follow the installed help for each task. If the shell cannot find `eudic`,
   use the absolute path.
4. For first use, give the user the [Eudic authorization link](https://my.eudic.net/OpenAPI/Authorization).
   Ask them to sign in and copy the token privately. Run
   `"$HOME/.local/bin/eudic" login` to open the masked Keychain dialog.
   Never inspect the clipboard, token, dialog, or Keychain contents.
   On upgrades, try the existing credential first.
5. Verify access with `"$HOME/.local/bin/eudic" studylists list`. Report
   success without displaying private entries. Suggest “Show five words from my default Eudic studylist.”

For help with sign-in, updates, or removal, see the [user guide](docs/getting-started.md).
