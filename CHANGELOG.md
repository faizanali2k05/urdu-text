# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

Note that below 1.0.0, `0.x.y` → `0.(x+1).0` is the breaking bump: Cargo treats
`0.1` and `0.2` as incompatible majors.

## [Unreleased]

## [0.1.1]

### Added

- `normalize_for_search` for search indexing and PDF/OCR post-processing: ASCII
  digits and zero-width space as a word boundary.
- `word_tokens`, a zero-allocation iterator over borrowed word-like slices.
- `normalize_into`, a reusable output buffer for batch normalization.
- `eq_normalized_with`, comparison using an explicit `Options` value.
- Regression tests for mixed-script text, word boundaries, combining hamza,
  all 128 option combinations, and buffer reuse.

### Compatibility

- Existing public functions, `Options` fields, and default normalization
  behavior are unchanged. No dependencies were added.

## [0.1.0] - 2026-07-25

Initial release.

### Added

- `normalize` and `normalize_with` — single pass, one allocation.
- `Options` with seven independent steps: `expand_presentation_forms`,
  `fold_letters`, `strip_aerab`, `strip_tatweel`, `strip_format_marks`,
  `ascii_digits`, `collapse_whitespace`. All default `true` except
  `ascii_digits`. `Options::none()` for an all-off starting point.
- `eq_normalized` for comparing text from different sources.
- Per-character primitives: `fold_letter`, `is_aerab_char`,
  `presentation_base`, `expand_ligature`, `to_ascii_digit`, and the constant
  `TATWEEL`.
- Standalone `strip_tatweel` and `strip_aerab`.
- Folds: kaf family → `ک` U+06A9, ye family → `ی` U+06CC, he family → `ہ` U+06C1,
  `ۀ` → `ۂ`, `ة` → `ۃ`, Arabic-Indic digits → Urdu digits, Arabic Presentation
  Forms-B → base letters, lam-alef ligatures → two characters.
- Explicitly **not** folded, and covered by tests: `آ` → `ا`, `ے` → `ی`,
  `ھ` → `ہ`, and stripping hamza U+0654/U+0655.

### Notes

- `rust-version` is intentionally not declared; see "Open questions" in the
  README.
- The teh marbuta, izafat, ZWNJ and Quranic-mark decisions are flagged in the
  README as open questions pending review by native speakers. They are the most
  likely source of behaviour changes in 0.2.

[Unreleased]: https://github.com/faizanali2k05/urdu-text/compare/v0.1.1...HEAD
[0.1.1]: https://github.com/faizanali2k05/urdu-text/compare/v0.1.0...v0.1.1
[0.1.0]: https://github.com/faizanali2k05/urdu-text/releases/tag/v0.1.0
