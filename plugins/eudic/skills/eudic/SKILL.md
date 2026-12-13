---
name: eudic
description: Use Eudic (欧路词典) to list and manage the user's studylists (生词本), saved words, and word notes (笔记).
---

Use the bundled executable at `../../bin/eudic` relative to this SKILL.md.
Resolve the path from the skill directory, independent of the working directory.
If it is unavailable, use `~/.local/bin/eudic` or `eudic` on PATH.
For setup, follow https://github.com/gameofby/eudic-cli/blob/main/INSTALL.md.

On macOS, the CLI reads the token from Keychain for the official API.
For setup or replacement, run `eudic login` and let the user enter the
token in the masked dialog. Never inspect the dialog, clipboard, or token.
`EUDIC_API_TOKEN` takes priority and is required on other platforms or for
custom API origins. Keep credentials out of commands, logs, and chat.

Use English by default. For French, German, or Spanish, add `--language fr`,
`--language de`, or `--language es` to each command.

- Use `studylists list` to resolve a name to an ID. Preserve the ID exactly.
  ID 0 selects the default studylist. If names are ambiguous, ask which ID to use.
- Use `studylists create NAME`, `studylists rename ID NEW_NAME`, or
  `studylists delete ID CURRENT_NAME` for requested changes.
- Use `words list ID` or `words get WORD` to read saved words.
  Use `words add ID WORD...` or `words remove ID WORD...` for a batch.
  Use `words save WORD` with optional `--context TEXT`, `--star NUMBER`,
  and repeated `--category-id ID` options for one word.
- Use `notes list`, `notes get WORD`, `notes save WORD TEXT`, or `notes delete WORD`.

Pass each phrase and note as a single, safely quoted argument. For complete
word or note lists, start at `--page 0 --page-size 100` and advance until a
page has fewer than 100 entries. Report any incomplete results.

Make only the changes the user requests. Check the exit status before reporting
success. Read JSON from standard output. A successful delete can return empty
output. If a write times out, check the current state before retrying.
