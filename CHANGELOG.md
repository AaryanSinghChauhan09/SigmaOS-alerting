# Changelog

## Unreleased

### Added

- Add JSON persistence and full alerting CLI (2026-12-07, `9842a2d`)

### Fixed

- --help prints usage to stdout and exits 0 (2026-12-15, `062be98`)
- replace 50 duration_since(UNIX_EPOCH).unwrap() with unwrap_or_default — pre-epoch clock no longer panics (2026-12-08, `86abeb0`)

### Changed

- Initial wiki content for SigmaOS-SigmaOS-alerting component (2026-11-20, `58dd42f`)
