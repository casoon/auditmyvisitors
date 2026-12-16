# Changelog

All notable changes to auditmyvisitors are listed here. auditmyvisitors follows
[Semantic Versioning](https://semver.org/): while in 0.x, a minor version may contain breaking changes.

## [Unreleased]

### Added

- **Install:** Installers for macOS and Linux (shell) and Windows (PowerShell) in every release; they verify the SHA-256 checksum and install into `~/.local/bin`. Details: [Installation](https://casoon.github.io/auditmyvisitors/docs/getting-started/installation/).
- **Releases:** builds for Linux arm64 and Windows arm64, a `sha256.sum` file, a CycloneDX SBOM and signed build provenance for every release file; binaries are built with `cargo auditable`.

### Changed

- **Releases:** releases are built by dist and ship archives named `auditmyvisitors-<target>.tar.gz` (`.zip` on Windows) instead of bare binaries. `install.sh` hands over to the release installer and still honours `INSTALL_DIR`.
- **Pages:** the project site uses the current shared theme (0.27.0).
- **Pages:** the footer links the matching CASOON service page.
- **Pages:** the project site replaces the former product website; the README links its privacy page.
- **Pages:** the start page shows a "Works with" band for GA4 and Search Console, a release teaser,
  an FAQ and a closing link to the quickstart, and the footer follows the page language (theme 0.12.3).

