# Eudic CLI user guide

The `eudic` command reads and changes Eudic studylists, saved words, and notes.
It works in Terminal and in a local Codex chat.

## Requirements

- An Apple silicon Mac
- macOS
- An Eudic account
- Codex for the plugin
- Permission to use the Eudic Open API

The current release contains an Apple silicon macOS executable and a Codex
plugin.

## Install

### Use Codex

Open a local Codex chat.
Send this message.

> Install the Eudic CLI from https://github.com/gameofby/eudic-cli/blob/main/INSTALL.md. Run `eudic help`. Help me save my Eudic token with the private macOS dialog.

For a Chinese session, send this message.

> 请按 https://github.com/gameofby/eudic-cli/blob/main/INSTALL.md 安装欧路词典命令行工具。运行 `eudic help`，然后打开私密对话框，让我保存欧路词典授权码。

The URL gives Codex the full installation process.
You do not need to clone the repository.

### Use Terminal

Run this command.

```sh
installer="$(mktemp)" && curl -fsSL https://raw.githubusercontent.com/gameofby/eudic-cli/main/install.sh -o "$installer" && sh "$installer"
```

The installer uses the latest GitHub release.
It verifies `SHA256SUMS` before installation.
It installs the command at `~/.local/bin/eudic`.
It installs the `eudic` skill from the `eudic-releases` marketplace.
The skill uses its bundled `eudic` executable.

Open a new terminal window.
Check the installation.

```sh
eudic --version
eudic help
```

If your current shell cannot find `eudic`, use the complete path.

```sh
"$HOME/.local/bin/eudic" help
```

## Get the Eudic token

1. Open the [Eudic Open API documentation](https://my.eudic.net/OpenAPI/Doc_Index).
2. Select **获取授权**.
3. If Eudic asks you to sign in, complete the sign-in.
4. Return to the [authorization page](https://my.eudic.net/OpenAPI/Authorization) if necessary.
5. Copy the token.

The token can start with `NIS `.
Copy the complete value.
Keep the token out of chat and screenshots.

## Save the token

Run this command.

```sh
eudic auth login
```

A private macOS dialog opens.
The field hides the entered text.
Paste the token into the field.
Select **Save**.

The command stores the token in macOS Keychain.
It does not write the token to the terminal, a configuration file, or the repository.

| Keychain field | Value |
| --- | --- |
| Service | `eudic-cli` |
| Account | `api.frdic.com` |

The service name keeps compatibility with earlier CLI releases.

### Check the Keychain

Use this command to test the saved token without environment overrides.

```sh
env -u EUDIC_API_TOKEN -u EUDIC_API_BASE_URL eudic auth status
```

The command prints `{"authenticated": true}` when Eudic accepts the token.

macOS can ask for Keychain access after an upgrade.
Select **Always Allow** one time if the dialog names `/usr/bin/security`.
Release `0.0.6` and later use this stable system helper, so later `eudic`
updates do not create a new Keychain application identity.

### Replace the token

Run `eudic auth login` again.
Paste the new token into the private dialog.
The CLI replaces the Keychain item.

## Connect to Codex

The `eudic` plugin skill uses the bundled executable.
The skill runs `eudic help` for the complete agent instructions.
In a local Codex chat, send this first request.

> Run `eudic help`. Then show my English studylists.

After Codex reads the help, send a task.

> Show five words from my default English studylist. Quiz me one at a time.

You can ask Codex to make a change.
State the target studylist and the exact change.

> Add “serendipity” to my default English studylist. If it already has a note, show the note before you change it.

Codex operates on the same Mac account.
It uses the Keychain token that you saved with `eudic auth login`.

Check the plugin installation.

```sh
codex plugin list --marketplace eudic-releases
```

The list shows `eudic` as installed.

## Commands

### Studylists

```sh
eudic studylists list
eudic studylists create "Travel"
eudic studylists rename STUDY_LIST_ID "French travel"
eudic studylists delete STUDY_LIST_ID "French travel"
```

Use the current name when you delete a studylist.

### Words

```sh
eudic words list 0 --page 0 --page-size 25
eudic words get hello
eudic words save hello --star 3 --context "She said hello."
eudic words add 0 hello "take action"
eudic words remove 0 hello "take action"
```

The default studylist ID is `0`.
Copy other IDs from `eudic studylists list`.
Keep all digits in an ID.

Use more than one `--category-id` option to save one word in more than one studylist.

```sh
eudic words save hello --category-id 0 --category-id STUDY_LIST_ID
```

### Notes

```sh
eudic notes list --page 0 --page-size 25
eudic notes get hello
eudic notes save hello "A common greeting"
eudic notes delete hello
```

`notes save` can replace an existing note.
Read the note first when a replacement is not intended.

## Languages

The language option is global.
You can put it before or after a subcommand.

```sh
eudic --language fr studylists list
eudic studylists list --language fr
```

| Value | Language |
| --- | --- |
| `en` | English |
| `fr` | French |
| `de` | German |
| `es` | Spanish |

## Pagination

Page numbers start at `0`.
The default page size is `100`.

```sh
eudic words list 0 --page 0 --page-size 100
eudic words list 0 --page 1 --page-size 100
```

Increase the page number by one until the response contains fewer entries than the page size.
An incomplete pagination result does not prove that the list is empty.

## Output and exit codes

The CLI writes JSON to standard output.
It writes errors to standard error.

| Exit code | Meaning |
| --- | --- |
| `0` | Success |
| `1` | Runtime error |
| `2` | Invalid arguments |

HTTP 204 returns no output and exit code `0`.
After a write timeout, read the current data before you retry the write.

## Environment variables

### `EUDIC_API_TOKEN`

This variable overrides macOS Keychain.
This variable is necessary on non-macOS systems.

Do not put a token directly in shell history.
Use the secret facility of your shell or automation system.

### `EUDIC_API_BASE_URL`

This variable changes the API origin for development tests.
Use an HTTPS origin.
An HTTP origin is permitted only for loopback addresses.
The official origin is `https://api.frdic.com`.
Keychain is used only with the official origin.

## Upgrade

Run the installation command again.
The installer gets the latest release and verifies its checksum.
It replaces the CLI and refreshes the Codex plugin.
The Keychain token stays in place.

## Uninstall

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

Open **Keychain Access** to remove the saved token.
Find service `eudic-cli` and account `api.frdic.com`.
Delete this item.

## Troubleshooting

| Symptom | Action |
| --- | --- |
| `zsh: command not found: eudic` | Open a new terminal window or run `export PATH="$HOME/.local/bin:$PATH"`. |
| The download fails | Check network access to GitHub. Run the installer again. |
| The checksum fails | Do not install the file. Download the release again. |
| Codex plugin installation fails | Run `codex --version`, then run the installer again. |
| The login dialog does not open | Run `eudic auth login` from a local Terminal session. |
| Eudic returns HTTP 401 | Create a current token and run `eudic auth login` again. |
| Eudic returns HTTP 403 | Check the Eudic account permission. |
| Eudic returns HTTP 429 | Wait for the rate limit to reset. |
| Codex cannot find `eudic` | Send Codex the complete path `~/.local/bin/eudic`. |
| The list is empty | Check the account, language, and Eudic sync status. |
