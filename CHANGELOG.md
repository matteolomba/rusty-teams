# Changelog

## [Unreleased]

### Changed
- Synced with upstream main through adcf6e93: blocked contacts and accepting chats from new people, emoji categories, bot answers with their sources, and fixes to calls, calendar, channels and the composer.


## [0.13.0-rc.1] - 2026-12-29

### Changed
- Synced with upstream main through 8d32d913 (0.12.0 and the 0.13 nightlies). The app crates now live in `crates/ui`, as upstream.
- Where upstream has its own version of something the fork carried, the fork's copy is gone: API keys in the keyring (upstream ADR 0128; keys the fork saved move over on the first start), people's calendars, slot drag in the calendar, compact chat rows, message links, spell check, chat list width, text sizes, host checks for the account token, and about 1300 unused texts.
- Still the fork's own: update modes (Off, Manual, Automatic, Release page) with the fork's releases and issue tracker, Agents and MCP off until switched on, transcripts opt-in, accent colors and font pickers (kept per account, not in `settings.toml`), Italian wording, Greek texts for the fork's settings, and the hardening of WebRTC, WebView2 and CalDAV.
- The live transcript keeps 10,000 lines instead of 200.

### Security
- Updated crates with advisories: heapless, rustix, webpki-root-certs (embedded onnxruntime), and the yanked field-offset.

### Fixed
- Agents and MCP really stay off until they are switched on in Settings: no server, no entry in other programs, no agent menus. Whoever used them in 0.10.1-rc.1 has to switch them on once.
- A guest org uses the update mode of the home org.
- A crash on Windows waits until its dump is written.
- A second WebView2 host in the same process starts.
- Update checks ask the fork's releases again, and the download's digest is checked before a swap.
- Calls, lost in an earlier merge: a new offer without a DTLS fingerprint is accepted, a stuck audio device no longer blocks a call, and microphone and computer sound never feed the call at the same time.
- A call accepted without audio or video data ends with a message instead of hanging, and a failed ringing shows why the person could not be reached.
- Names show in chats when the profile lookup answers in its other form.
- A file with a name OneDrive refuses now uploads.
- The Italian header of pinned chats says "Fissati", like the rest of the app.


## [0.10.1-rc.1] - 2026-12-18

### Changed
- Synced with upstream main (319 commits, up to v0.11.0-nightly): per-locale catalogs extended, people calendars, table and call fixes; fork Italian coverage and maintenance choices kept.
- Upstream ADRs kept; fork ADRs renumbered to 0051 (app-wide settings file) and 0052 (write windows).


## [0.8.0-rc.2] - 2026-12-13

### Fixed
- Merged upstream main (2026-12-13): a message with thousands of nested lists no longer crashes the app (#474), Firefox keeps the sign-in session across app restarts on Linux (#448).


## [0.8.0-rc.1] - 2026-12-12

### Changed
- Synced with upstream main through 50d734f4 (102 commits): per-locale files (en/de/es/fr/it/nl/pl/pt-BR) replace the single app.yml, fork Italian keys merged into en/de/it; 0.8.0 upstream features (Markdown/Mermaid preview, video clips in app, second account side by side, personal-account read-receipt gate, spell check).
- Integrated upstream PRs #473, #472, #470, #469, #467, #466, #463, #462, #453, #451 (clean) and #399, #450, #166, #459, #437, #461, #351 (conflicts resolved).
- Skipped: PR #454 (same scrolling fix as #383, already in upstream main), PR #407 (changes requested upstream), all draft PRs.


## [0.7.0-rc.12] - 2026-12-03

### Changed
- Synced with upstream main through dace8d06: message previews, emoji rendering, presence on avatars, replies keeping quotes, faster startup sync, screen share quality, and many sign-in/window/notification fixes.


## [0.7.0-rc.11] - 2026-12-01

### Changed
- Synced with upstream main through d436dd6d: renegotiation while camera is on, screen share in 1:1 calls, sharing UI improvements, calendar classic route, sign-in fixes, and chat/composer refactors.
- Integrated upstream's calling fixes for renegotiation and screen sharing.


## [0.7.0-rc.10] - 2026-11-29

### Changed
- Synced with upstream main through 6f153287: URL host parser and link gate, message time fixes, Defender for Cloud Apps sign-in handling, Google OAuth client in Settings, and the merged upstream fixes for calls, diagnostics and audio.
- Integrated upstream PRs #164, #163 and #153: version/OS on bug reports, sign-in fallback when Teams has no IC3 token, and redrawing filtered views only on their own data changes.
- Added the `upstream-fork-sync` skill with a ready prompt and the full update workflow.

## [0.7.0-rc.9] - 2026-11-27

### Added
- The share banner, share bar and share menu now show whether computer audio is actually transmitted, not shared, or requested but not started, and explain what other people hear.

## [0.7.0-rc.8] - 2026-11-27

### Fixed
- Test calls no longer end with `InvalidFinalAnswerMediaDescriptions`: the echo invitation keeps the captured empty media-description shape while group offers keep their seeded descriptions and bandwidth.

## [0.7.0-rc.7] - 2026-11-27

### Changed
- Synced the MSAL unseal helper with upstream and added the review fixes for Windows persistence: one success is enough, a closed tab or WebDriver BiDi does not count, and Retry also wakes the page-runner backoff.

## [0.7.0-rc.6] - 2026-11-27

### Changed
- Integrated upstream PRs #147 (quiet Wayland portal stop), #140 (quiet Linux audio-device dumps in diagnostics), #141 (Linux call tones on the saved Pulse sink) and #139 (macOS host-load report and early send limits).

### Fixed
- The code-block composer test no longer compares the internal `U+FFF9` header marker with visible text.

## [0.7.0-rc.5] - 2026-11-27

### Added
- Italian labels for calls, chat, settings, calendar, files, dialogs and notifications, so every screen follows the selected UI language.

### Changed
- Synced with `danieldaeschle/rusty-teams` up to `c5f9d259`; fork choices on updates, localization and the Windows release stay in place.
- CI checks `cargo fmt --check` on every pull request.

### Fixed
- Windows keeps the MSAL token-cache key while signed in, so a WebView2 restart no longer leaves the app online without tokens and reconnecting forever.
- Trouter disconnect reasons are written to the diagnostics log and the Reconnecting banner offers Retry.
- The MSAL cache key is persisted right after sign-in, so a crash or OOM kill no longer forces another sign-in.
- The stopped-screen-share notice and the Help yes/no values use translation keys that exist in all locales.

## [0.7.0-rc.4] - 2026-11-25

### Changed
- Synced with `danieldaeschle/rusty-teams` up to `797e287e`; fork choices on updates, localization and PR gate preserved.
- Message preview preference now uses the Teams key `simpleCollabUserSettings.hasUserEnabledMessagePreviews`, with a fallback to the legacy key.
- Workspace Clippy lints for undocumented `unsafe` blocks and attributes without a reason.

### Fixed
- Guest org with interactive MFA: `AADSTS50076` is no longer dropped, the splash no longer blocks org switching, and a Return to home org action is available.
- Browser shutdown bounds the MSAL cache-key save to 500 ms and validates cookie fields.
- Strict parsing for agent settings and sessions, web shadow events, and local files: unknown fields and decode errors are no longer silently ignored.
- Remote screen share: folded `applicationsharing-video` lines keep their slot, the indicator and route work without a subscription link, and an already-active share is routed when the call is answered.
- Initial video descriptions and bandwidth seed on group offers, aligned with Teams.
- Session rejections and answers without an SDP answer now end the call with an explicit state instead of being ignored.
- Active share line sent as `sendonly` and stop tag `;v_2`/`;v_1` chosen from the camera state.
- Direct renegotiation modes aligned with Teams: no `ScreenViewer` in the offer, `Video` in the answer when the video line is accepted.
- Realtime reconnect with backoff from 5 seconds to 5 minutes and jitter; the `/tpsUpdate/calendar` push updates the calendar.
- Chat list sends `startTime=0` and `targetType` on the first page, as in the web client.

## [0.7.0-rc.3] - 2026-11-25

### Added
- Local semgrep gate with pinned GitHub Actions and a documented security baseline.

### Fixed
- FFI, WebRTC and diagnostics hardening: no panic crosses native callbacks, logs and dumps are redacted and signal-safe, and retries and downloads have explicit limits.
- Disabled Windows self-swap, test-only IPC commands, silent SSO, Chromium flags that weakened protection, and unnecessary diagnostic features.


## [0.7.0-rc.2] - 2026-11-24

### Added
- Configurable update mode in Settings > General: `Off`, `Manual` (default), `Automatic`, `Release page`. The feed points to the fork and rejects upstream assets.

### Fixed
- The staged tag is compared with the released version, not the build id; calendar loading and colour indices were refactored without changing behaviour.

## [0.7.0-rc.1] - 2026-11-24

### Added
- "Show message preview" setting in the chat list: with preview off, rows become a single line.
- Denser Compact mode in conversations.
- Create meetings by dragging over empty calendar slots.
- People calendars from free/busy, with a dedicated settings group and custom colours.
- System idle detection on Linux through Wayland `ext-idle-notify-v1` with an X11 fallback.
- Native macOS picker for sharing a window (to test on macOS 14+).
- Italian UI translation, selectable in settings and applied automatically when the system language is Italian.

### Fixed
- VAAPI is no longer chosen as the default encoder; explicit selection remains available.
- Channel, team and tag mentions are rebuilt when a message is edited (to verify with a real Teams session).
- Handle `X_GetImage` `BadMatch` under X11 (to verify on real X11).
