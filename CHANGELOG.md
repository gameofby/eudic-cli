# Changelog

All notable changes to this project are recorded in this file.
The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).
This project uses [Semantic Versioning](https://semver.org/).

## [Unreleased]

## [0.0.7] - 2026-12-13

- Added `eudic auth login` for macOS Keychain storage and `eudic auth status` to check the active credential.
- Kept `eudic login` as a shortcut.

## [0.0.6] - 2026-12-13

### Changed

- Changed Keychain reads and writes to use the stable macOS `security` helper.
- Reused the system helper identity for Keychain approval across CLI and plugin updates.

## [0.0.5] - 2026-12-13

### Added

- Added a Codex plugin with a bundled `eudic` command and a focused skill.
- Added current Codex plugin and marketplace metadata.
- Added automated release-package validation.

### Changed

- Changed the release archive to include the CLI, plugin, and local marketplace.
- Changed the installer to register and install the Codex plugin by default.

## [0.0.4] - 2026-12-13

### Changed

- Reorganized the package into CLI, authentication, HTTP, configuration, and command modules.
- Reduced the release archive to the `eudic` executable and its checksum.
- Reworked the installer for direct installation from a GitHub URL.
- Added automatic `zsh` path setup for new sessions.
- Replaced plugin instructions with complete guidance from `eudic help`.

### Removed

- Removed the unused generated OpenAPI client.
- Removed obsolete generated client and marketplace setup.

### Added

- Added continuous integration for formatting, Clippy, and tests.
- Added a security policy and a detailed user guide.

## [0.0.3] - 2026-12-13

### Changed

- Added the complete agent workflow to built-in help.

## [0.0.2] - 2026-12-13

### Changed

- Added the release installation and Keychain login flow.

## [0.0.1] - 2026-12-13

### Added

- Added the first Apple silicon CLI release.
