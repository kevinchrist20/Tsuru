# Tsuru 0.4.0

## Highlights

- **New: YAML ↔ JSON Converter** — paste YAML to get formatted JSON, or turn JSON into
  YAML. Anchors and aliases are resolved, comments are dropped on the JSON side, and
  quoted strings that look like booleans or numbers keep their type.
- **New: JSON ↔ XML Converter** — convert with a predictable mapping: object keys become
  elements, arrays repeat the element name, attributes use `@name`, text uses `#text`,
  and the root element name is configurable.
- **New: CSV ↔ JSON Converter** — turn header-driven CSV rows into an array of JSON
  objects, or write an array of objects back to CSV. Comma, semicolon and tab delimiters
  are supported, and nested JSON values are written as compact JSON strings.
- **All conversions live in Data & Converters** — YAML, XML and CSV sit alongside the JSON
  formatter and diff.
- **20 tools in one offline toolbox** — the 13 tools from 0.0.1, the JSON Formatter from
  0.2.0, JSON Diff and the two color tools from 0.3.0, plus the three new converters.
- **Consent-based auto-updates** — updates stay signature-verified and are offered through
  the bottom-left dialog; download when you choose, then confirm the restart to upgrade.
- **Same local-first foundation** — no accounts and no telemetry. Every tool operation runs
  on your machine; the only network request is the update check you enable.

## Platforms

- macOS builds for Apple Silicon (aarch64) and Intel (x86_64).
- Windows installers (MSI/NSIS).
- Linux packages (deb, rpm, AppImage).

## Notes

- 160 Rust unit tests and 61 frontend tests cover the codecs, JSON tools, color utilities, converters and shared UI logic.
- Installs from 0.0.2 onward can update in-app; 0.0.1 must download 0.4.0 manually.
- XML has no native types or arrays: text values come back as strings and repeated
  elements become JSON arrays.
- The full roadmap lives in `REQUIREMENTS.md`.
