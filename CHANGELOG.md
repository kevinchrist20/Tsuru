# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and this
project adheres to [Semantic Versioning](https://semver.org/).

## [Unreleased]

## [0.5.0] - 2026-12-11

### Added

- **Hash Generator** in **Cryptography & Security**: MD5, SHA-1, SHA-256 and SHA-512 for
  text and local files, with lowercase hex or Base64 output. Files are streamed through
  the hasher and never uploaded.
- **HMAC Generator** for the same algorithms and inputs, with a secret key and RFC 4231
  known-answer tests.
- **Password Generator** with a 4–128 character length, configurable lowercase/uppercase/
  digits/symbols, optional ambiguous-character exclusion, unbiased OS randomness and an
  entropy-based strength meter.
- Native file picker via `tauri-plugin-dialog` for hash and HMAC file inputs.

## [0.4.0] - 2026-12-08

### Added

- **YAML ↔ JSON Converter** in the **Data & Converters** category: parse YAML into
  formatted JSON (anchors and aliases resolved, comments dropped) and emit YAML from JSON.
- **JSON ↔ XML Converter** with a predictable mapping: object keys become elements,
  arrays repeat the element name, attributes use `@name`, text uses `#text`, and the root
  element name is configurable.
- **CSV ↔ JSON Converter**: header-driven CSV rows become an array of objects and back,
  with comma, semicolon and tab delimiters. Nested JSON values are written as compact
  JSON strings.

## [0.3.0] - 2026-12-08

### Added

- **JSON Diff / Compare** with path-aware structural changes: ignores formatting and
  object key order, reports added/removed/changed values with before/after content, and
  can compare arrays as unordered collections so reordering alone is not a change.
- **Everyday Helpers** category with a **Color Converter** (HEX ↔ RGB ↔ HSL, alpha,
  native picker) and an **Image Color Picker** (local image sampling, median-cut
  dominant palette, direct picker and one-click code copy).

## [0.2.0] - 2026-12-07

### Added

- **JSON Formatter / Validator / Minifier** under a new **Data & Converters** category:
  pretty-print with 2- or 4-space indentation, minify, and report syntax errors with
  line/column locations. Object key order and large numeric literals are preserved via
  `serde_json`'s `preserve_order` and `arbitrary_precision` features.

## [0.0.2] - 2026-11-25

### Added

- **Auto-update support** with a consent-based flow: the app checks GitHub releases in
  the background, and when an update is found a dialog in the bottom-left corner offers
  the download. After the download finishes (with progress), the user confirms to
  restart and upgrade immediately. Updates are signature-verified with a minisign
  public key, and macOS/Windows/Linux artifacts are uploaded to releases as
  `latest.json` + signed bundles via the Release workflow.

## [0.0.1] - 2026-11-25

### Added

- Initial Tsuru MVP on Tauri 2 + Vue 3 with a shared codec UI (`CodecPanel`, `ModeTabs`,
  `ValuePanel`, `useCodec`) and a view registry that routes every tool.
- **Encoders & Decoders**: Base64 (URL-safe alphabet, padding, RFC 2045 line wrapping),
  Base64 Image (local JPG/PNG, drag & drop, 8 MB limit), URL (component and full-URL
  modes), HTML entities, Hex, Binary, Base32, Unicode escapes (surrogate pairs),
  Punycode/IDN and Quoted-Printable (RFC 2045 soft breaks).
- **Generators**: Slugs (accent transliteration) and UUID (batches of 1/5/10).
- **Cryptography & Security**: JWT Decoder (decode-only, with an explicit
  "not verified" warning).
- Dashboard with tool search, category grouping and a coming-soon fallback for
  unregistered routes.
- Typed Tauri IPC: auto-generated command bindings plus ts-rs export of structured
  payloads (`JwtParts`).
- Test suites: 93 Rust unit tests across all codecs and 29 Vitest tests for the shared
  UI logic.
