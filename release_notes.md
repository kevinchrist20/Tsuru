# Tsuru 0.5.0

## Highlights

- **New: Hash Generator** — compute MD5, SHA-1, SHA-256 or SHA-512 for text or a local
  file. Results can be copied as lowercase hex or Base64. Files are streamed through the
  hasher locally and are never uploaded.
- **New: HMAC Generator** — keyed versions of the same four algorithms for text and
  files, with a show/hide secret-key field.
- **New: Password Generator** — choose a length from 4 to 128 characters and any mix of
  lowercase, uppercase, digits and symbols. Ambiguous characters can be excluded, every
  selected set is guaranteed to appear, and a live entropy meter shows the strength.
- **Cryptography & Security now has four tools** — the three new tools join the existing
  JWT Decoder, for 23 tools in total.
- **Consent-based auto-updates** — updates stay signature-verified and are offered through
  the bottom-left dialog; download when you choose, then confirm the restart to upgrade.
- **Same local-first foundation** — no accounts and no telemetry. Hashes, keys, files and
  passwords stay on your machine; the only network request is the update check you enable.

## Platforms

- macOS builds for Apple Silicon (aarch64) and Intel (x86_64).
- Windows installers (MSI/NSIS).
- Linux packages (deb, rpm, AppImage).

## Notes

- 184 Rust unit tests and 61 frontend tests cover the codecs, JSON tools, converters,
  crypto tools and shared UI logic.
- Installs from 0.0.2 onward can update in-app; 0.0.1 must download 0.5.0 manually.
- MD5 and SHA-1 are included for compatibility and checksums; prefer SHA-256 or SHA-512
  for new work.
- File hashing uses the native file picker. Files are read locally by the Rust backend
  and are never uploaded.
- The full roadmap lives in `REQUIREMENTS.md`.
