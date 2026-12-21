# Next steps

Updated: 2026-12-11
Current release: **0.4.0** (20 tools)
In progress: **0.5.0 — Cryptography & Security** (implemented on `feat-crypto-tools`, awaiting review)
Next release: **0.6.0 — Text utilities**

## Housekeeping before 0.5.0

- `main` now reports `0.4.0` in `package.json`, `tauri.conf.json` and `Cargo.toml`; the
  0.4.0 release bump is merged. No action needed.

## 0.5.0 — Cryptography & Security

Status: implemented — 184 Rust tests, 61 frontend tests, lint and build passing.

Goal: round out the category (currently only the JWT Decoder) with three tools that share
one crypto core.

### Hash Generator

- Algorithms: MD5, SHA-1, SHA-256, SHA-512.
- Inputs: text and local files.
- Output: lowercase hex or Base64.
- File selection uses the native dialog (`tauri-plugin-dialog`); Rust streams the file
  through the hasher instead of loading it into memory.
- Tests: known vectors for every algorithm, text/file parity, invalid algorithm/encoding.

### HMAC Generator

- Same four algorithms with a secret key.
- Inputs: text and local files.
- Output: lowercase hex or Base64.
- Tests: RFC 4231 vectors for HMAC-MD5/SHA-1/SHA-256/SHA-512, file parity, empty-key error.

### Password Generator

- Configurable length (4–128) and character sets: lowercase, uppercase, digits, symbols.
- Option to exclude ambiguous characters (`O 0 I l 1 |` and lookalikes).
- Guarantees at least one character from each selected set, then shuffles.
- Uses the OS random source (`getrandom`) with unbiased selection.
- Returns the password, pool size and entropy bits for the strength meter in the UI.
- Tests: length, selected sets present, ambiguous exclusion, entropy, invalid options.

### Shared implementation

- `src-tauri/src/services/crypto/{hash,hmac,password}.rs`.
- `src-tauri/src/commands/crypto.rs`.
- `pick_file` command backed by `tauri-plugin-dialog` (no npm plugin needed).
- Frontend views built on `BaseView`, with Text/File tabs for Hash and HMAC, and a
  dedicated Password view with a strength meter.
- New `ToolRoute` entries under `ToolCategory.Cryptography`, dashboard icons and registry.
- Tool count becomes 23.

## Group roadmap after 0.5.0

### 0.6.0 — Text utilities (frontend-only, fast)

- Clean Paste
- Case Converter
- Lorem Ipsum Generator
- Text Diff Checker

Markdown Previewer stays separate because it needs a renderer plus HTML sanitization.

### 0.7.0 — Everyday helpers

- Unix Timestamp Converter
- Cron Expression Parser
- QR Code Generator
- ASCII / Unicode Table

### 0.8.0 — Validation

- Regex Tester
- Common validators: email, URL, IPv4/IPv6, credit card (Luhn)
- JSON Schema comes later because it needs a schema engine.

### 0.9.0 — Data leftovers

- Query String Parser
- URL Parser
- Number Base Converter

### Deferred / separate projects

- JSON Crack–style visualizer
- YAML Crack–style visualizer
- JSON → Dart model generator

## Decisions

- Group by shared internals, one branch and one release per group.
- Crypto tools are offline and local; no network calls, no telemetry.
- File inputs go through the native dialog, not raw path entry.
- Known-answer tests are required for every hash and HMAC algorithm.

## Verification

```bash
pnpm lint
pnpm test
pnpm build
(cd src-tauri && cargo test)
```

Release checklist: update `CHANGELOG.md`, `release_notes.md`, `README.md` and
`REQUIREMENTS.md`; run the release workflow with `0.5.0`.
