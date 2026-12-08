# Tsuru 0.1.0

## Highlights

- **New: JSON Formatter / Validator / Minifier** — paste JSON to pretty-print it with 2- or
  4-space indentation, minify it to a single line, or validate it with exact line/column
  error locations. Object key order and large numeric literals are preserved exactly.
- **New: JSON Diff / Compare** — compare two documents structurally with path-aware
  results such as `$.user.name` and `$.items[0]`. Formatting and object key order are
  ignored, added/removed/changed values show before and after content, and an optional
  toggle treats arrays as unordered collections.
- **New: Color Converter and Image Color Picker** — convert between HEX, RGB and HSL with
  a native picker and alpha support, or load a local image and click any pixel to sample
  its color. The image picker also extracts a dominant palette and works without an image
  via the built-in picker.
- **New Data & Converters and Everyday Helpers categories** — JSON tools now have their own
  dashboard section, and the color tools live under Everyday Helpers.
- **Consent-based auto-updates** — Tsuru checks GitHub releases in the background. When an
  update is available, a dialog in the bottom-left corner lets you choose when to download;
  after the signed download finishes with progress, you confirm the restart to upgrade.
  Updates are verified with a minisign public key.
- **17 tools in one offline toolbox** — the 13 tools from 0.0.1 (Base64, Base64 Image, URL,
  HTML entities, Hex, Binary, Base32, Unicode escapes, Punycode/IDN, Quoted-Printable,
  Slugs, UUID and JWT Decoder) plus the JSON Formatter / Validator / Minifier, JSON Diff /
  Compare, Color Converter and Image Color Picker.
- **Same local-first foundation** — no accounts and no telemetry. Every tool operation runs
  on your machine; the only network request is the update check you enable.

## Platforms

- macOS builds for Apple Silicon (aarch64) and Intel (x86_64).
- Windows installers (MSI/NSIS).
- Linux packages (deb, rpm, AppImage).

## Notes

- 122 Rust unit tests and 61 frontend tests cover the codecs, JSON tools, color utilities and shared UI logic.
- Installing 0.1.0 over 0.0.1 must be done manually; in-app auto-updates take over from
  0.1.0 onward.
- The full roadmap lives in `REQUIREMENTS.md`.
