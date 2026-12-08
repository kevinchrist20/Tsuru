# Tsuru 0.3.0

## Highlights

- **New: JSON Diff / Compare** — compare two JSON documents structurally, with paths such
  as `$.user.name` and `$.items[0]`. Formatting and object key order are ignored,
  added/removed/changed values show before and after content, and an optional toggle
  compares arrays as unordered collections.
- **New: Color Converter and Image Color Picker** — convert between HEX, RGB and HSL with
  a native picker and alpha support, or load a local image, click any pixel to sample its
  color, and extract a dominant palette. The built-in picker also works without an image.
- **New Everyday Helpers category** — the color tools now have their own dashboard section.
- **17 tools in one offline toolbox** — the 13 tools from 0.0.1, the JSON Formatter /
  Validator / Minifier from 0.2.0, plus JSON Diff / Compare, Color Converter and Image
  Color Picker.
- **Consent-based auto-updates** — updates stay signature-verified and are offered through
  the bottom-left dialog; download when you choose, then confirm the restart to upgrade.
- **Same local-first foundation** — no accounts and no telemetry. Every tool operation runs
  on your machine; the only network request is the update check you enable.

## Platforms

- macOS builds for Apple Silicon (aarch64) and Intel (x86_64).
- Windows installers (MSI/NSIS).
- Linux packages (deb, rpm, AppImage).

## Notes

- 122 Rust unit tests and 61 frontend tests cover the codecs, JSON tools, color utilities and shared UI logic.
- Installs from 0.0.2 onward can update in-app; 0.0.1 must download 0.3.0 manually.
- Next up: YAML ↔ JSON, JSON ↔ XML and CSV ↔ JSON conversions.
- The full roadmap lives in `REQUIREMENTS.md`.
