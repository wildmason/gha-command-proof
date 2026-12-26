# Changelog

## 2.0.0 - Unreleased

- **Breaking:** Replaced the unmaintained `chrono` dependency (`RUSTSEC-2026-0543`) with `jiff`. `Receipt::checked_at` now has type `jiff::Timestamp` instead of `chrono::DateTime<chrono::Utc>`.
- **Breaking:** Markdown receipt output renders `Checked at` in RFC 3339 UTC (`...Z`) instead of `chrono`'s `... UTC` display format.
- Preserved byte-compatible JSON serialization for `Receipt::checked_at` (RFC 3339 UTC with trailing `Z` and `0`/`3`/`6`/`9` fractional digits, matching `chrono`'s `SecondsFormat::AutoSi`), keeping `schema_version` at `1`.

## 1.0.0 - 2026-05-11

- Initial release.
- Added workflow command parser for modern `::...::` and legacy `##[...]` syntax.
- Added `add-mask`, `stop-commands`, annotation, group, deprecated-command, and disabled-command validation.
- Added environment-file parser for `GITHUB_ENV`, `GITHUB_OUTPUT`, `GITHUB_STATE`, `GITHUB_PATH`, and `GITHUB_STEP_SUMMARY`.
- Added text, JSON, and Markdown receipts.
- Added CLI modes for command streams, single environment files, and complete step boundaries.
