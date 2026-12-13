# Security policy

## Token handling

The CLI protects the Eudic token with these rules.

- `eudic auth login` reads the token through a hidden macOS dialog.
- The CLI stores the token in macOS Keychain.
- Keychain access uses the stable Apple-signed `/usr/bin/security` helper.
- The CLI marks the authorization header as sensitive.
- Error messages do not contain the request URL or token.
- The release installer verifies the SHA-256 checksum before installation.

Do not put a token in a public issue, chat, screenshot, or source file.
Use the masked dialog for a local macOS installation.

Keychain applies access approval to the system helper. If you grant it
permanent access, another local process can use that helper to read the item
while the Keychain is unlocked.

## Supported versions

Security fixes apply to the latest published release.

## Report a vulnerability

Use the repository's private [security advisory form](https://github.com/gameofby/eudic-cli/security/advisories/new).
Include the affected version, a short description, and safe reproduction steps.
Do not include a real Eudic token.
