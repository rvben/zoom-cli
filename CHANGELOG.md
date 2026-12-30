# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/).

## [Unreleased]

## [0.2.13](https://github.com/rvben/zoom-cli/compare/v0.2.12...v0.2.13) - 2026-12-30

### Fixed

- Argument errors say what is wrong: which argument or subcommand is missing, which values are accepted, and the suggestion for a mistyped name
- Text output, the default in a terminal, reports errors as plain text instead of JSON; JSON output keeps the error object

## [0.2.12](https://github.com/rvben/zoom-cli/compare/v0.2.11...v0.2.12) - 2026-12-30

### Fixed

- `recordings start`, `stop`, `pause` and `resume` control the recording of a live meeting instead of always failing; they need the `meeting:update:in_meeting_controls:admin` scope

## [0.2.11](https://github.com/rvben/zoom-cli/compare/v0.2.10...v0.2.11) - 2026-12-30

### Added

- `meetings summary` prints the AI Companion summary of a past meeting
- `recordings transcript` downloads the transcript Zoom keeps with a meeting when no cloud recording has one

### Changed

- `recordings transcript` reports a meeting without a transcript as not found (exit code 3) instead of succeeding without output
- `recordings transcript` reports a transcript that Zoom is still processing as the new retryable error kind `not_ready` (exit code 1)

### Fixed

- `zoom init` lists the scopes a regular Zoom account needs instead of those for master accounts, and names the scopes of more commands

## [0.2.10](https://github.com/rvben/zoom-cli/compare/v0.2.9...v0.2.10) - 2026-12-24

### Added

- **nix**: add reproducible packages and native CI checks ([fa51632](https://github.com/rvben/zoom-cli/commit/fa5163214db98829473ca8e3b1fce32b49c84f7c))

### Fixed

- save recording files under their reported extension ([e33cb30](https://github.com/rvben/zoom-cli/commit/e33cb306d74ef168c503fc0fc0f329eb35adfee2))
- keep every downloaded recording file ([1c860db](https://github.com/rvben/zoom-cli/commit/1c860db3e77fa6baed71330660d576108da1a0c6))

## [0.2.9](https://github.com/rvben/zoom-cli/compare/v0.2.8...v0.2.9) - 2026-09-27

### Fixed

- **deps**: update rustls to 0.23.45 for RUSTSEC-2026-0285 ([33ca679](https://github.com/rvben/zoom-cli/commit/33ca67951363d7400ad5e5b6c65dd077477f9505))

## [0.2.8](https://github.com/rvben/zoom-cli/compare/v0.2.7...v0.2.8) - 2026-09-03

### Added

- **auth**: standardize authentication workflow ([02077dd](https://github.com/rvben/zoom-cli/commit/02077dd76d05663bf301f9d6f1124db8618fbb0a))

### Fixed

- **release**: use package version in dry runs ([0ad9bd4](https://github.com/rvben/zoom-cli/commit/0ad9bd4fac6559c9f01e28b03d4d62ea27a94079))
- **ci**: install pinned Rust components ([2124aed](https://github.com/rvben/zoom-cli/commit/2124aed1980bfde40c29a90bf573a761cdc824db))
- **release**: scope assets to the current tag ([6f0055e](https://github.com/rvben/zoom-cli/commit/6f0055ecdbb1786ebe1e7e0f672916e3ba36512b))

## [0.2.6](https://github.com/rvben/zoom-cli/compare/v0.2.5...v0.2.6) - 2026-06-20

### Added

- **schema**: fill missing output_fields for all commands ([6f4df02](https://github.com/rvben/zoom-cli/commit/6f4df025ad2d2480350a1d12649da90cf03ccdbc))

## [0.2.5](https://github.com/rvben/zoom-cli/compare/v0.2.4...v0.2.5) - 2026-06-11

### Added

- make zoom CLI fully compliant with The CLI Spec v0.2 (24/24) ([ffedf5f](https://github.com/rvben/zoom-cli/commit/ffedf5f9c814d9e79c943fae64ee6983eb14ea80))

## [0.2.4](https://github.com/rvben/zoom-cli/compare/v0.2.3...v0.2.4) - 2026-04-03

### Added

- **init**: improve OAuth URL hint and add next steps block ([cd7777d](https://github.com/rvben/zoom-cli/commit/cd7777d42bc8ed582404884438a2ce8d53dbc71c))

## [0.2.3](https://github.com/rvben/zoom-cli/compare/v0.2.2...v0.2.3) - 2026-04-03

## [0.2.2](https://github.com/rvben/zoom-cli/compare/v0.2.1...v0.2.2) - 2026-04-03

## [0.2.1](https://github.com/rvben/zoom-cli/compare/v0.2.0...v0.2.1) - 2026-04-02

### Added

- show pagination progress when fetching multiple pages ([e5e3364](https://github.com/rvben/zoom-cli/commit/e5e336472b9cb153afed1d5020d0a758b2342359))
- **config**: add zoom config delete command ([5841781](https://github.com/rvben/zoom-cli/commit/5841781a42e68c0c3568e9f16b06030fa19ec9ed))
- **reports**: add zoom reports participants command ([fcf08dc](https://github.com/rvben/zoom-cli/commit/fcf08dcf19186a3613f84af701d67114abd27ce6))
- **recordings**: add transcript download command ([c7b8fff](https://github.com/rvben/zoom-cli/commit/c7b8fff658e57b296d27e2632cf98e9187925ef8))
- **users**: add create, deactivate, and activate commands ([eb4fc29](https://github.com/rvben/zoom-cli/commit/eb4fc2900837add72d7ecc75227c6e8ae68a5517))
- **meetings**: add zoom meetings invite command ([051e7e6](https://github.com/rvben/zoom-cli/commit/051e7e6e4471ae01d30e3102c78ca18fe602fe17))

### Fixed

- add clickable link to missing-scope error message ([c71f3ba](https://github.com/rvben/zoom-cli/commit/c71f3bae31479e7fd3103dff05800a6b2afd1e4f))
- parse Zoom error JSON and give actionable guidance for scope errors ([9ffac38](https://github.com/rvben/zoom-cli/commit/9ffac3889c124684a354be1f05b3538a1837b7fe))
- hoist safe_topic out of per-file loop in recordings::download ([fa409c8](https://github.com/rvben/zoom-cli/commit/fa409c84f5363c1261a7c2f97b60ccb0873d3861))
- **config,recordings**: exit non-zero when config delete aborts non-interactively, output structured JSON from transcript ([ed6f9f7](https://github.com/rvben/zoom-cli/commit/ed6f9f73d1379d64394e1747d2c77fb04c3d6c1c))

## [0.2.0](https://github.com/rvben/zoom-cli/compare/v0.1.0...v0.2.0) - 2026-04-02

### Added

- **init**: redesign interactive setup with excellent UX ([2bc79df](https://github.com/rvben/zoom-cli/commit/2bc79dfc82e18f476e69ea7aaaa4416d3fce2c23))
- **config**: add zoom config show command ([dbe8490](https://github.com/rvben/zoom-cli/commit/dbe84901f3618e6c17542ae6fd8e5c52a741eb29))

### Fixed

- double-encode recording UUIDs and write downloads atomically ([f346939](https://github.com/rvben/zoom-cli/commit/f346939569336d808e5c02f7c2029c55e7273169))
- unreachable!() in send_with_retry was reachable, causing panics ([ceb905d](https://github.com/rvben/zoom-cli/commit/ceb905d7b12dfbc25fa8a7150daf2a5f09158375))
- transparent token refresh on 401, --permanent flag for recordings delete ([fdae155](https://github.com/rvben/zoom-cli/commit/fdae155e096e953c4a6634a177abb9c7ce2ab6cf))
