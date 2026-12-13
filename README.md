# eudic-cli

`eudic-cli` is a Rust command-line tool for Eudic (欧路词典). Use it to
manage studylists, save words with example sentences, and edit notes.
Commands return JSON that you can use in shell scripts.

## Quick start

After installation, sign in and list the first 25 words in your default studylist.

```sh
eudic-cli login
eudic-cli studylists list
eudic-cli words list 0 --page-size 25
```

The login dialog saves your [Eudic API token](https://my.eudic.net/OpenAPI/Authorization)
in macOS Keychain. Run `eudic-cli login` again to replace the token.

## Install on macOS (Apple silicon)

Use the [GitHub CLI](https://cli.github.com/) to download the latest
[release](https://github.com/gameofby/eudic-cli/releases/latest).
The following commands verify the checksum before installation.

```sh
(
  set -eu
  cd "$(mktemp -d)"
  gh release download --repo gameofby/eudic-cli -p eudic-cli-macos-arm64 -p SHA256SUMS
  shasum -a 256 -c SHA256SUMS
  mkdir -p "$HOME/.local/bin"
  install -m 755 eudic-cli-macos-arm64 "$HOME/.local/bin/eudic-cli"
)
export PATH="$HOME/.local/bin:$PATH"
eudic-cli --version
```

For future terminal sessions, include `~/.local/bin` in your shell profile’s `PATH`.

## Authentication

On macOS, `eudic-cli login` opens a masked input field. Paste the token and
select **Save**. The Keychain service is `eudic-cli` and the account is
`api.frdic.com`.

For scripts, you can supply the token through `EUDIC_API_TOKEN`. This variable
takes priority over Keychain. It is required on other platforms and for custom
API origins. The CLI accepts the token with or without the `NIS ` prefix.

## Commands

```sh
eudic-cli studylists list
eudic-cli studylists create "Travel"
eudic-cli studylists rename "$STUDYLIST_ID" "French travel"
eudic-cli studylists delete "$STUDYLIST_ID" "French travel"

eudic-cli words list 0 --page 0 --page-size 25
eudic-cli words add 0 hello "take action"
eudic-cli words get hello
eudic-cli words save hello --star 3 --context "She said hello."
eudic-cli words remove 0 hello "take action"

eudic-cli notes list --page 0 --page-size 25
eudic-cli notes save hello "A common greeting"
eudic-cli notes get hello
eudic-cli notes delete hello
```

Set `STUDYLIST_ID` to the ID from `studylists list` or `studylists create`. ID `0` selects the default studylist. To save one word in multiple studylists, repeat the `--category-id` option on `words save`.

The default language is English. Use `--language fr`, `--language de`, or `--language es` to select French, German, or Spanish. Use `eudic-cli <command> --help` to see the available options.

The CLI writes Eudic's JSON response to standard output. A successful HTTP 204 response produces empty output. Errors go to standard error and return a nonzero exit code.

## Local tests

```sh
cargo test --workspace --locked
```

The integration tests run the compiled CLI against a local HTTP server. They use a test token and can run without an Eudic account. The default API origin is `https://api.frdic.com`. Set `EUDIC_API_BASE_URL` to use another server. Use an HTTPS origin or an HTTP origin at `127.0.0.1` or `[::1]`.

## Optional Codex plugin

Install the CLI first. Run these commands from the repository root. The plugin supplies the Eudic
skill. The skill calls the Rust executable on your PATH.

```sh
eudic-cli --version
codex plugin marketplace add "$PWD"
codex plugin add eudic-cli@gameofby-eudic
codex plugin list --marketplace gameofby-eudic
```

Keep the checkout in place for local marketplace updates. Use the access instructions above. Restart the desktop
app and open a new chat. Try “List my Eudic studylists.”
