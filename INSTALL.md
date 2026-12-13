# Install the Eudic CLI

This guide is for a user or a local Codex agent.
It installs the `eudic` command from a GitHub URL.
You do not need to clone the repository or install Rust.

## Requirements

- An Apple silicon Mac
- macOS
- An Eudic account
- Codex for the plugin installation
- Network access to GitHub and Eudic

Use `--cli-only` if you do not need the Codex plugin.

## Ask Codex to install it

Open a local Codex chat and send this message.

> Install the Eudic CLI from https://github.com/gameofby/eudic-cli/blob/main/INSTALL.md. Run `eudic help`. Help me save my Eudic token with the private macOS dialog.

For a Chinese Codex session, send this message.

> 请按 https://github.com/gameofby/eudic-cli/blob/main/INSTALL.md 安装欧路词典命令行工具。运行 `eudic help`，然后打开私密对话框，让我保存欧路词典授权码。

## Install from Terminal

Open Terminal and run this command.

```sh
installer="$(mktemp)" && curl -fsSL https://raw.githubusercontent.com/gameofby/eudic-cli/main/install.sh -o "$installer" && sh "$installer"
```

The command completes these steps.

1. It downloads the latest [GitHub release](https://github.com/gameofby/eudic-cli/releases/latest).
2. It verifies the release with `SHA256SUMS`.
3. It installs the plugin and bundled CLI in `~/.local/share/eudic/marketplace`.
4. It installs `eudic@eudic-releases` in Codex.
5. It installs `~/.local/bin/eudic`.
6. It adds `~/.local/bin` to new `zsh` sessions when necessary.

Open a new Terminal window after the installation.
Then run this command.

```sh
eudic --version
```

The output starts with `eudic`.
Check the Codex plugin.

```sh
codex plugin list --marketplace eudic-releases
```

### Manual download

You can download the [Apple silicon archive](https://github.com/gameofby/eudic-cli/releases/latest/download/eudic-macos-arm64.tar.gz) directly.
Use the [release page](https://github.com/gameofby/eudic-cli/releases/latest) to verify `SHA256SUMS`.
The archive contains the Codex marketplace, plugin, skill, and `eudic`
executable.

For a manual install, move the executable to a directory in your `PATH`.
Then make it executable and verify it.

```sh
mkdir -p "$HOME/.local/bin"
mv plugins/eudic/bin/eudic "$HOME/.local/bin/eudic"
chmod 755 "$HOME/.local/bin/eudic"
"$HOME/.local/bin/eudic" --version
```

## Create the Eudic token

1. Open the [Eudic Open API authorization page](https://my.eudic.net/OpenAPI/Authorization).
2. Sign in to the account that contains your Eudic data.
3. Select **获取授权** or the authorization button.
4. Copy the displayed token.

Keep the token private.
Do not send it in a chat, screenshot, issue, or terminal command.

## Save the token in Keychain

Run this command.

```sh
eudic auth login
```

The command opens a macOS dialog with a hidden answer field.
Paste the token into this field.
Select **Save**.

The CLI stores the token in macOS Keychain.
The Keychain service is `eudic-cli`.
The account name is `api.frdic.com`.
The CLI does not print the token.

If macOS asks for Keychain access later, confirm that the `eudic` command is the requesting application.

## Check the connection

Run this command.

```sh
eudic auth status
```

The command prints `{"authenticated": true}` when Eudic accepts the token.
HTTP 401 usually means the token is not valid.
HTTP 403 usually means the token does not have the required permission.

## Use the Codex plugin

The installer registers the `eudic-releases` marketplace and installs
`eudic@eudic-releases`.
The plugin skill uses its bundled executable.

Run this command in Codex before the first Eudic task.

```sh
eudic help
```

Then send a normal request.

> Show five words from my default English Eudic studylist. Give me one example sentence for each word.

You can use Chinese.

> 从我的欧路英语生词本里选五个词。逐个考我，等我回答后再给出释义和例句。

Codex can use the installed command in a local chat.

The plugin includes these files.

| Component | Purpose |
| --- | --- |
| `plugins/eudic/bin/eudic` | Bundled command |
| `plugins/eudic/skills/eudic/SKILL.md` | Agent instructions |
| `plugins/eudic/.codex-plugin/plugin.json` | Plugin metadata |
| `.agents/plugins/marketplace.json` | Local marketplace metadata |

## Upgrade

Run the Terminal install command again.
The installer replaces the executable and plugin and keeps the Keychain token.
Use `eudic auth login` only when you need a new token.

## Remove

Remove the executable.

```sh
rm "$HOME/.local/bin/eudic"
```

Remove the Codex plugin and marketplace.

```sh
codex plugin remove eudic
codex plugin marketplace remove eudic-releases
rm -r "$HOME/.local/share/eudic"
```

To remove the saved token, open **Keychain Access**.
Find the password item for service `eudic-cli` and account `api.frdic.com`.
Delete this item.

For complete examples and troubleshooting, read the [user guide](docs/getting-started.md).
