# Start using Eudic with Codex

You can ask Codex to work with your Eudic (欧路词典) vocabulary and notes.
The first example reads five words. It leaves your lists and notes intact.

## What you need

- **An Apple silicon Mac.** Open the Apple menu and select **About This Mac**.
  Look for an Apple M-series chip. The download targets macOS on Apple silicon.
- **A local Codex session.** Open Codex on that Mac. Use the same macOS account
  each time so the app can access your Keychain. If you only want the command,
  skip to [Terminal installation](#terminal-installation).
- **Your Eudic account.** Use the account that holds your synced vocabulary.

## 1. Ask Codex to install Eudic

Copy the message below into a new local chat.

> Follow https://github.com/gameofby/eudic-cli/blob/main/INSTALL.md to install Eudic on this Mac. Set up the command and skill. Open the secure login window and check that you can read my studylists.

如果你习惯用中文，可以发送这句话：

> 请按 https://github.com/gameofby/eudic-cli/blob/main/INSTALL.md 在这台 Mac 上安装欧路词典工具和技能。打开密码输入框让我填写授权码，再检查能否读取生词本。

Codex downloads the [Mac package](https://github.com/gameofby/eudic-cli/releases/latest/download/eudic-macos-arm64.tar.gz)
and checks its checksum. If you see a permission request, review the download
and installation paths. The installer puts the `eudic` command in
`~/.local/bin` and the plugin files in `~/.local/share/eudic/marketplace`.
The plugin contains both the executable and the instructions Codex uses to run it.

Ask Codex to confirm the version and check that **eudic@eudic-releases**
is enabled. The command and plugin have separate version numbers.

## 2. Get your token and save it privately

1. Open [Eudic Open API](https://my.eudic.net/OpenAPI/Doc_Index) and select
   **获取授权**. You can also go straight to the
   [authorization page](https://my.eudic.net/OpenAPI/Authorization).
2. If you see **登录**, sign in. If you land on your account home page,
   open the authorization link again.
3. Copy the token. If it begins with `NIS `, copy the entire value.
4. Return to your Mac's **Eudic CLI** dialog. Paste the token into the
   masked field and select **Save**. Keep the token out of chat and screenshots.
   If the dialog is missing, ask Codex to run `eudic login`.
5. Ask Codex to check the connection. If macOS requests Keychain access,
   check that `eudic` is the requesting app before selecting **Allow**.

Saving the token and checking it are separate steps. A successful check means
Eudic returned your list data. An empty list is a valid result. The words
and notes you ask Codex to retrieve can appear in your conversation.

## 3. Try your first request

Open a new chat so Codex loads the skill. If necessary, quit and reopen
the desktop app. Try one of these requests.

> Show five words from my default English Eudic studylist. Give me a short example sentence for each word.

> 列出我的法语生词本，让我选一个。用里面的单词出一道填空题，先别告诉我答案。

To save something, tell Codex which studylist to use. This example changes
your account.

> Add “serendipity” to my default English studylist. If it already has a note, show it to me first. Otherwise, save “A happy discovery by chance” as a note.

## Troubleshooting

| What you see | What to do |
| --- | --- |
| Codex cannot open the installation link | Give it the [raw instructions](https://raw.githubusercontent.com/gameofby/eudic-cli/main/INSTALL.md) in a local session with network access. |
| Codex cannot find the plugin command | Ask it to check the bundled Codex CLI or follow the [Codex setup guide](https://developers.openai.com/codex/cli/). |
| The download or checksum check fails | Ask Codex to retry the full installation. Stop if the checksum fails again. |
| The skill is missing | Open a new chat. Ask Codex to check that `eudic@eudic-releases` is installed and enabled. |
| The login window does not appear | Confirm that Codex is running on this Mac. Ask it to run `~/.local/bin/eudic login`. |
| Eudic returns HTTP 401 | Check that you used the correct account. Ask Codex to open the login window again and paste a current token there. |
| Eudic returns HTTP 403 or 429 | Check your account permissions and Eudic request limits. Wait before retrying. |
| The list is empty | Check the account, language, and sync status in Eudic. Ask for the list names before selecting one. |

## Terminal installation

For a direct download, use the [Apple silicon archive](https://github.com/gameofby/eudic-cli/releases/latest/download/eudic-macos-arm64.tar.gz).
It contains the executable at `plugins/eudic/bin/eudic`, the skill, and
plugin metadata. Downloading the archive alone does not register the plugin.

To install only the command, open Terminal with Command–Space and run this
block. The [installer](https://github.com/gameofby/eudic-cli/blob/main/install.sh)
downloads the archive and verifies its SHA-256 checksum. Omit `--cli-only`
to install the Codex plugin too.

```sh
installer="$(mktemp)" &&
  curl -fsSL https://raw.githubusercontent.com/gameofby/eudic-cli/main/install.sh -o "$installer" &&
  /bin/sh "$installer" --cli-only
```

Check the version, sign in using step 2, and list your words.

```sh
export PATH="$HOME/.local/bin:$PATH"
eudic --version
eudic login
eudic studylists list
eudic words list 0 --page 0 --page-size 5
```

For future Terminal windows, include the `export PATH` line in your shell
profile. The default zsh configuration file is `~/.zshrc`.

The default studylist ID is `0`. Copy other IDs exactly. The first page is
`0`. Use `--language en` (English), `fr` (French), `de` (German), or `es`
(Spanish). For example, run `eudic --language fr studylists list`.
See the [command examples](../README.md#commands) for more options.

For scripts, `EUDIC_API_TOKEN` takes priority over Keychain. The CLI reads
Keychain only for `https://api.frdic.com`. To check the saved token without
any environment overrides, run the following command.

```sh
env -u EUDIC_API_TOKEN -u EUDIC_API_BASE_URL eudic studylists list
```

## Update or remove Eudic

**Update.** Send the installation message again and ask Codex to check
the saved token first. For a CLI-only installation, repeat the Terminal
installation block. macOS may request Keychain access for the new executable.

**Replace a token.** Ask Codex to open `eudic login` and use the masked field.

**Remove the tools.** Ask Codex to remove the plugin `eudic@eudic-releases`,
then its marketplace `eudic-releases`, then the installed executable and
marketplace directory listed in step 1. Specify whether to keep the saved token.

**Remove the saved token yourself.** In Keychain Access, find the password
item for account `api.frdic.com` under the original service name `eudic-cli`.
Delete that item to remove the local copy. Manage the authorization separately
on [Eudic's site](https://my.eudic.net/OpenAPI/Authorization).
