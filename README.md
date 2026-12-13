# Eudic for Codex

Use your own Eudic (欧路词典) vocabulary in Codex. Ask for a quiz on saved
words, look up a note, or save a phrase from a conversation.

## Install

**On a Mac with Apple silicon**, open a local Codex chat and paste this message.

> Install Eudic for me using https://github.com/gameofby/eudic-cli/blob/main/INSTALL.md. Install both the `eudic` command and the Codex skill. Help me sign in through the private macOS dialog.

中文用户可以直接把这句话发给 Codex：

> 请按 https://github.com/gameofby/eudic-cli/blob/main/INSTALL.md 安装欧路词典命令行工具和 Codex 技能，打开系统输入框让我填写授权码，然后验证连接。

Sign in on the [Eudic authorization page](https://my.eudic.net/OpenAPI/Authorization).
Copy the token and paste it **only into the masked Eudic CLI window**.
Select **Save**. The command stores your token in macOS Keychain.

[Step-by-step guide](docs/getting-started.md) · [Download the Mac package](https://github.com/gameofby/eudic-cli/releases/latest/download/eudic-macos-arm64.tar.gz) · [Release notes](https://github.com/gameofby/eudic-cli/releases/latest)

## Try it in a new Codex chat

> Show me five words from my default Eudic studylist. Quiz me one at a time and wait for my answer.

> 从我的欧路英语生词本里选 5 个词，逐个考我。等我回答后再给出释义和例句。

## Use Eudic in Terminal

The same package includes the standalone `eudic` command. See the
[Terminal instructions](docs/getting-started.md#terminal-installation) for CLI-only setup.
The following examples include changes to your account. Run only the commands you need.

## Commands

```sh
eudic studylists list
eudic studylists create "Travel"
eudic studylists rename "$STUDYLIST_ID" "French travel"
eudic studylists delete "$STUDYLIST_ID" "French travel"

eudic words list 0 --page 0 --page-size 25
eudic words add 0 hello "take action"
eudic words get hello
eudic words save hello --star 3 --context "She said hello."
eudic words remove 0 hello "take action"

eudic notes list --page 0 --page-size 25
eudic notes save hello "A common greeting"
eudic notes get hello
eudic notes delete hello
```

Set `STUDYLIST_ID` to the ID from `studylists list` or `studylists create`. ID `0` selects the default studylist. To save one word in multiple studylists, repeat the `--category-id` option on `words save`.

The default language is English. Use `--language fr`, `--language de`, or `--language es` to select French, German, or Spanish. Use `eudic <command> --help` to see the available options.

The CLI writes Eudic's JSON response to standard output. A successful HTTP 204 response produces empty output. Errors go to standard error and return a nonzero exit code.
