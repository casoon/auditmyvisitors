# Changelog

All notable changes to auditmyvisitors are listed here. auditmyvisitors follows
[Semantic Versioning](https://semver.org/): while in 0.x, a minor version may contain breaking changes.

## [Unreleased]

## [0.4.0] - 2026-12-28

### Added

- **Install:** Installers for macOS and Linux (shell) and Windows (PowerShell) in every release; they verify the SHA-256 checksum and install into `~/.local/bin`. Details: [Installation](https://casoon.github.io/auditmyvisitors/docs/getting-started/installation/).
- **Releases:** builds for Linux arm64 and Windows arm64, a `sha256.sum` file, a CycloneDX SBOM and signed build provenance for every release file; binaries are built with `cargo auditable`.

### Changed

- **PDF:** tables, section headings and notice boxes have a slightly different look, the page number is centred, and table headings repeat on every page, because the PDF library was updated. The content is the same.
- **Releases:** releases are built by dist and ship archives named `auditmyvisitors-<target>.tar.gz` (`.zip` on Windows) instead of bare binaries. `install.sh` hands over to the release installer and still honours `INSTALL_DIR`.

### Fixed

- **PDF:** the last crawl date in the URL inspection table no longer runs over the page edge, and the period is labelled in English.

### Security

- **Dependencies:** updated to versions without the known vulnerabilities, among them the TLS, HTTP and JSON libraries; the unused `oauth2` package is gone. Two reports about `quick-xml` remain, which comes in through the PDF library.

## [0.3.2] - 2026-12-27

### Added

- **Releases:** every release ships a `SHA256SUMS` file and a signed build provenance attestation, and the installer verifies the download against it. Details: [Installation](https://github.com/casoon/auditmyvisitors#installation).

### Changed

- **Compare:** if the days after the change are not complete yet, both windows are shortened and the summary says so; the missing days no longer show up as a drop.
- **Pages:** the project site uses the current shared theme (0.30.4).
- **Pages:** the footer links the matching CASOON service page.
- **Pages:** the project site replaces the former product website; the README links its privacy page.
- **Pages:** the start page shows a "Works with" band for GA4 and Search Console, a release teaser,
  an FAQ and a closing link to the quickstart, and the footer follows the page language (theme 0.12.3).
- **Reports:** Search Console figures now end three days ago instead of yesterday, because Google publishes final data late. The missing days made every search trend look worse than it was, most of all with a short `--days`. Details: [Reports](https://casoon.github.io/auditmyvisitors/docs/guides/reports/).

### Fixed

- **AI traffic:** the trend counts the same sources in both periods; sources such as `www.perplexity.ai` were missing from the previous one and looked like growth.
- **Clusters:** the same data gives the same topic clusters on every run.
- **Compare:** a page without search data after the change is no longer reported as an improved ranking.
- **Export:** the `PARTIAL DATA` notice goes to stderr, so JSON and CSV written to stdout stay valid.
- **Growth:** pages and channels that lost all their sessions appear among the declining ones.
- **Login:** the browser no longer reports a successful login when access was denied, other browser requests no longer end the login, and waiting stops after two minutes.
- **Opportunities:** intent mismatches use the real engagement rate; it was always taken as 0 %.
- **Overview:** works without a Search Console property; the reports that need one are left out with a notice.
- **Page:** `--url` also finds the search figures for a path such as `/blog/my-article`, and an API error is reported instead of shown as 0.
- **PDF:** excluded pages are shown as excluded instead of unknown. The indexed URLs and the indexation rate of sitemaps are gone, because Google no longer maintains that figure.
- **Properties:** more than 50 Analytics accounts are listed completely.
- **Properties:** choosing "(skip)" for Search Console removes the previous selection instead of keeping it.
- **Queries:** the totals cover all queries of the period, not only the rows shown.
- **Queries:** intent signal words such as `abo` or `top` no longer match inside other words ("about", "laptop").
- **Reports:** long queries and URLs with umlauts or other non-ASCII characters no longer crash the output.
- **Top pages:** engagement rate, bounce rate and session duration are averaged over all channels by sessions; before, a single channel decided them.
- **Top pages:** clicks and impressions of several URLs with the same path add up instead of replacing each other.
- **Trends:** ranking losses stay visible next to many improvements, and the counts cover all jumps.
- **Trends:** the weekly trend compares the last two complete weeks; the running week is marked as partial.

