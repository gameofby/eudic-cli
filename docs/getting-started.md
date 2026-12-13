# Get started with Eudic CLI and Codex

Use `eudic-cli` to read your Eudic (欧路词典) vocabulary lists, save words, and
manage notes. You can work in Terminal or ask Codex to run the same commands.
The first three steps let you check your setup without changing your vocabulary.

[Install the CLI](#1-install-the-cli) · [Save your token](#2-save-your-eudic-token) · [Check access](#3-check-access) · [Connect Codex](#4-connect-codex) · [Troubleshoot](#troubleshooting)

## Before you start

- **Mac with Apple silicon.** Open the Apple menu and select **About This Mac**.
  Look for an Apple M-series chip. The current release provides a macOS arm64
  binary. Intel Mac, Windows, and Linux users need a separate build.
- **Eudic account.** Use the account that contains your synced vocabulary.
- **Terminal.** Press Command–Space, type `Terminal`, and press Return.
  Run each command block in order. You can install the CLI with the tools
  included in macOS. Codex is optional.

## 1. Install the CLI

Copy this block into Terminal. It downloads the
[latest release](https://github.com/gameofby/eudic-cli/releases/latest),
checks the SHA-256 checksum, and installs the executable for your user account.

```sh
(
  set -eu
  temp_dir="$(mktemp -d)"
  cd "$temp_dir"
  release="https://github.com/gameofby/eudic-cli/releases/latest/download"
  curl -fL --retry 2 -O "$release/eudic-cli-macos-arm64"
  curl -fL --retry 2 -O "$release/SHA256SUMS"
  shasum -a 256 -c SHA256SUMS
  mkdir -p "$HOME/.local/bin"
  install -m 755 eudic-cli-macos-arm64 "$HOME/.local/bin/eudic-cli"
  "$HOME/.local/bin/eudic-cli" --version
)
```

Look for `eudic-cli-macos-arm64: OK` and a version such as `eudic-cli 0.0.1`.
If the checksum fails, stop and see [Troubleshooting](#troubleshooting).

Make the command available in this Terminal window and future zsh sessions.
The default shell on recent Macs is zsh. If you use a different shell, add
`$HOME/.local/bin` to its search path using its startup file.

```sh
export PATH="$HOME/.local/bin:$PATH"
grep -qxF 'export PATH="$HOME/.local/bin:$PATH"' "$HOME/.zshrc" 2>/dev/null ||
  printf '\n%s\n' 'export PATH="$HOME/.local/bin:$PATH"' >> "$HOME/.zshrc"
command -v eudic-cli
eudic-cli --help
```

The path should end in `/.local/bin/eudic-cli`. Help should list `login`,
`studylists`, `words`, and `notes`.

## 2. Save your Eudic token

1. Open the [Eudic Open API page](https://my.eudic.net/OpenAPI/Doc_Index).
   Select **获取授权** to open the [authorization page](https://my.eudic.net/OpenAPI/Authorization).
2. If you see **登录**, sign in with your Eudic account. Return to the
   authorization page if the site sends you to your account home page.
3. Copy your authorization token. If the value starts with `NIS `, you can
   copy the entire value. Keep it out of chat, screenshots, and shell commands.
4. Run the following command in Terminal.

```sh
eudic-cli login
```

Paste the token into the masked **Eudic CLI** dialog and select **Save**.
Look for `Saved the Eudic token in macOS Keychain.` Copy some ordinary text
to replace the token on your clipboard.

The login command saves the token locally. The next step checks whether
Eudic accepts it. You can run `eudic-cli login` again to replace it.

## 3. Check access

Run these commands one at a time.

```sh
eudic-cli studylists list
eudic-cli words list 0 --page 0 --page-size 5
```

The first command lists your English studylists (生词本). The second reads up
to five words from the default studylist. If macOS asks for Keychain access,
check that the requesting app is `eudic-cli` before you select **Allow**.

Here is an example of the first response. Your names and IDs can differ.

```json
{
  "data": [
    {"id": "0", "language": "en", "name": "我的生词本"}
  ],
  "message": ""
}
```

An empty `data` array means the request returned no entries. Check the
language and studylist ID. Copy long IDs exactly, including all digits.

| Language | Option |
| --- | --- |
| English (default) | `--language en` |
| French | `--language fr` |
| German | `--language de` |
| Spanish | `--language es` |

For example, run `eudic-cli --language fr studylists list` to find your
French lists. Use the same language option when you read their words.
Pages start at zero. Increase `--page` by one to read the next page.

**You can stop here if you only want the CLI.** See the
[command examples](https://github.com/gameofby/eudic-cli#commands) for all operations.

## 4. Connect Codex

The plugin gives Codex a skill that runs your local executable. Use Codex
on the same Mac and under the same macOS account that saved the token.
The plugin uses the CLI for authentication. Results you request, such as
words and private notes, can appear in the Codex conversation.

### Check the prerequisites

```sh
git --version
codex --version
codex plugin --help
```

If macOS offers to install the Command Line Tools for Git, complete the
installation. If the `codex` command or its `plugin` subcommand is missing,
[install or update Codex CLI](https://developers.openai.com/codex/cli/).
Run `codex` once to sign in if prompted. Return to Terminal for the next step.

### Install the plugin

Run these commands from any directory. The first registers the public
repository as a source for plugins. The second installs the Eudic skill.

```sh
codex plugin marketplace add gameofby/eudic-cli --ref main
codex plugin add eudic-cli@gameofby-eudic
codex plugin list --marketplace gameofby-eudic --json
```

Find `eudic-cli@gameofby-eudic` under `installed`. Check that both
`installed` and `enabled` are `true`. The CLI and plugin have independent
version numbers.

### Try a read-only request

Start a new Codex session. If you use the desktop app, quit and reopen it
first. Paste this request into a new chat.

> Use the Eudic skill to list my English studylists. Show each name and ID.
> Do not change anything.

Compare the result with `eudic-cli studylists list` in Terminal. If Codex
requests permission to run the command, review the command before you allow it.
You can also ask in Chinese.

> 请用欧路词典技能列出默认英语生词本中的前五个单词，并解释它们的意思。只读，不修改生词本。

## 5. Save a word and a note

These examples **change your Eudic account**. Choose a new word if you
already have a note for `serendipity`. Saving a note can replace an existing one.

```sh
eudic-cli words add 0 serendipity
eudic-cli notes save serendipity "A happy discovery by chance."
eudic-cli notes get serendipity
```

The last command should return the saved note. For a phrase, put the words
in quotes, as in `eudic-cli words get "take action"`.

You can ask Codex to do the same work. For example,

> Add “resilient” to my default English studylist. If it already has a note,
> show me the note before changing it. Otherwise, save a short example sentence
> as a note and read it back.

## Troubleshooting

| Symptom | What to check |
| --- | --- |
| `command not found: eudic-cli` | Run `"$HOME/.local/bin/eudic-cli" --version`. If it works, repeat the PATH step. If the file is missing, repeat the download. |
| Checksum failed or download stopped | Repeat the full download block. If it fails again, check the two files on the same GitHub release and stop before installation. |
| `login` is unavailable | Run `type -a eudic-cli` to check for older copies. Use the executable in `~/.local/bin`. |
| Keychain access failed | Unlock the login keychain. Run `eudic-cli login` again under the same macOS account. |
| HTTP 401 | Check for an environment override using the command below. If access still fails, get a current token from Eudic and repeat step 2. |
| HTTP 403 or 429 | Check Eudic account permissions and request limits. Wait before retrying. |
| Terminal works but Codex cannot find the CLI | Restart Codex and ask it to run `~/.local/bin/eudic-cli --version` locally. A remote session has a different filesystem and Keychain. |
| Codex cannot find the skill | Check the plugin list in step 4. Confirm the marketplace name is `gameofby-eudic`. Open a new chat after installation. |

### Check for an old token or a custom API address

`EUDIC_API_TOKEN` takes priority over Keychain. The CLI uses Keychain only
for the official origin, `https://api.frdic.com`. To test the saved credential
for one command without displaying it, run

```sh
env -u EUDIC_API_TOKEN -u EUDIC_API_BASE_URL eudic-cli studylists list
```

If this succeeds while the regular command fails, remove stale overrides
from the environment that starts Terminal or Codex. For the current shell,
run `unset EUDIC_API_TOKEN EUDIC_API_BASE_URL`.

## Update or remove the tools

**Update the CLI.** Repeat the download block in step 1. Verify the version
and repeat the read-only check in step 3. macOS may ask you to allow the
updated executable to access Keychain.

**Update the plugin.** Refresh the Git marketplace, install the current
plugin, and start a new Codex session.

```sh
codex plugin marketplace upgrade gameofby-eudic
codex plugin add eudic-cli@gameofby-eudic
codex plugin list --marketplace gameofby-eudic --json
```

**Remove the plugin and its marketplace.** Run these commands if you installed
them with step 4.

```sh
codex plugin remove eudic-cli@gameofby-eudic
codex plugin marketplace remove gameofby-eudic
```

**Remove the CLI.** In Finder, press Command–Shift–G, enter `~/.local/bin`,
and move `eudic-cli` to the Trash.

**Remove the saved token.** Open Keychain Access, search for `eudic-cli`,
and delete the password item with account `api.frdic.com`. This removes the
local copy. Manage the authorization separately on the
[Eudic authorization page](https://my.eudic.net/OpenAPI/Authorization).
