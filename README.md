# Eudic CLI

Use [Eudic](https://www.eudic.net/) (欧路词典) studylists, words, and notes from a terminal or Codex.
The command name is `eudic`.
The repository name is `eudic-cli`.
The release includes a Codex plugin with a bundled CLI and skill.

## Install

### Install with Codex

Open a local Codex chat and send this message.

> Install the Eudic CLI from https://github.com/gameofby/eudic-cli/blob/main/INSTALL.md. Run `eudic help`. Help me save my Eudic token with the private macOS dialog.

你可以在中文 Codex 会话中发送这条消息。

> 请按 https://github.com/gameofby/eudic-cli/blob/main/INSTALL.md 安装欧路词典命令行工具。运行 `eudic help`，然后打开私密对话框，让我保存欧路词典授权码。

### Install from a terminal

Run this command in Terminal on an Apple silicon Mac.

```sh
installer="$(mktemp)" && curl -fsSL https://raw.githubusercontent.com/gameofby/eudic-cli/main/install.sh -o "$installer" && sh "$installer"
```

The installer downloads the latest GitHub release.
It verifies the SHA-256 checksum.
It installs `~/.local/bin/eudic`.
It installs the `eudic` Codex plugin and its local marketplace.
It adds `~/.local/bin` to new `zsh` sessions when necessary.

Use this command if you want the standalone CLI only.

```sh
installer="$(mktemp)" && curl -fsSL https://raw.githubusercontent.com/gameofby/eudic-cli/main/install.sh -o "$installer" && sh "$installer" --cli-only
```

You can also [download the latest release directly](https://github.com/gameofby/eudic-cli/releases/latest).
The complete instructions are in [INSTALL.md](INSTALL.md).

## Create and save a token

1. Open the [Eudic authorization page](https://my.eudic.net/OpenAPI/Authorization).
2. Sign in to your Eudic account.
3. Select **获取授权** or the authorization button.
4. Copy the token.
5. Run `eudic auth login`.
6. Paste the token into the private macOS dialog.
7. Select **Save**.
8. Run `eudic auth status` to check the connection.

The token is stored in macOS Keychain under the service name `eudic-cli`.
The CLI uses the stable macOS `security` helper for Keychain access.
This access method does not change when the `eudic` binary is updated.
Do not put the token in chat, source code, command arguments, or logs.

If `eudic` is not available in the current terminal, open a new terminal window or run this command.

```sh
export PATH="$HOME/.local/bin:$PATH"
```

## Use with Codex

The plugin includes the `eudic` skill and a bundled `eudic` executable.
The skill runs `eudic help` for authentication, pagination, safe-write, and
output instructions.
Open a local Codex chat and send this message.

> Run `eudic help`. Then show five words from my default English Eudic studylist.

Codex uses the same Keychain item as the terminal command.
The [detailed guide](docs/getting-started.md) shows more Codex examples.

Check the installed plugin.

```sh
codex plugin list --marketplace eudic-releases
```

## Commands

```sh
eudic studylists list
eudic studylists create "Travel"
eudic studylists rename "$STUDYLIST_ID" "French travel"
eudic studylists delete "$STUDYLIST_ID" "French travel"

eudic words list 0 --page 0 --page-size 25
eudic words get hello
eudic words save hello --star 3 --context "She said hello."
eudic words add 0 hello "take action"
eudic words remove 0 hello "take action"

eudic notes list --page 0 --page-size 25
eudic notes get hello
eudic notes save hello "A common greeting"
eudic notes delete hello
```

Use `--language en`, `fr`, `de`, or `es` to select a language.
The default language is English.
The default studylist ID is `0`.
Use `eudic help` for the complete agent workflow.
Use `eudic help words save` for command-specific help.

## Output

The CLI writes Eudic JSON responses to standard output.
It writes errors to standard error.

| Exit code | Meaning |
| --- | --- |
| `0` | Success |
| `1` | Runtime error |
| `2` | Invalid arguments |

A successful HTTP 204 response has no output.

## Development

```sh
cargo fmt --all -- --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --all-targets --locked
```

Read [SECURITY.md](SECURITY.md) before you report a security issue.
Read [CHANGELOG.md](CHANGELOG.md) for release changes.
