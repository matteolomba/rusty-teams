---
status: proposed
date: 2026-11-23
---

# ADR 0200: Secrets live in the OS keyring, the cache is owner-only

## Context

ADR 0019 moved CalDAV app passwords to the OS keyring, but Google OAuth tokens (access and refresh), API keys of chat agent profiles and the MCP bearer token stayed in plain text in the `meta` table of the cache database, next to the cached messages. The database and its WAL files were created with the default umask, readable by other local users. Options were: encrypt the whole database (SQLCipher, key in the keyring), move only the secrets to the keyring, or only tighten file permissions.

## Decision

API keys of chat agent profiles go through `Store::secret` / `set_secret` / `delete_secret`. The app installs `KeyringVault` (service `rusty-teams`, user `<database file>/<key>`) on each cache it opens; a guest org uses the secrets of the home org, like the settings they belong to. A store without a vault (tests, the CLI, demo mode) keeps a secret in `meta` under `secret:<key>`. Keyring calls run on their own thread, as the keyring crate asks for its tokio Secret Service backend, and each key is read once per session.

Plain values move to the vault the first time they are loaded: those inside the agent settings of old versions, and those under `secret:<key>` from the fork's 0.10.1-rc.1, which opened the cache without the vault. Such a copy is newer than the keyring's value, so it wins, and it goes only once the keyring has taken it.

When the keyring fails, a new value stays in memory for the running session and is never written to the database instead, like the CalDAV password in ADR 0019. A secret the keyring could not read is not taken as missing: it is not cached and a save does not delete it. Removing a profile and signing out delete its key from the keyring.

Google refresh tokens and CalDAV passwords have keyring entries of their own (ADR 0019 and upstream's calendar accounts). The MCP bearer token stays in `meta`: the `teams` command reads it there (ADR 0096), and it only opens a server on this computer.

On unix the database file and its `-wal`/`-shm` files are `0600` and the data directory is `0700`.

## Consequences

- No API key in the cache database when a keyring is available; the cached messages and the MCP token stay unencrypted, protected by file permissions and disk encryption.
- Without a working keyring (no Secret Service on a headless Linux box) a new API key lasts one session.
- A build without the vault finds no API keys after the move: they have to be entered again.
- Flatpak needs `org.freedesktop.secrets`, as for ADR 0019.
